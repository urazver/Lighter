use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use windows::Win32::Media::Audio::{
    eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator, MMDeviceEnumerator,
    AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
    COINIT_MULTITHREADED,
};

#[derive(Clone)]
pub struct AudioLevelMonitor {
    level_bits: Arc<AtomicU32>,
}

impl AudioLevelMonitor {
    pub fn start() -> Self {
        let level_bits = Arc::new(AtomicU32::new(0.0f32.to_bits()));
        let clone = level_bits.clone();
        thread::spawn(move || {
            run_loopback_thread(clone);
        });
        Self { level_bits }
    }

    pub fn current_level(&self) -> f32 {
        f32::from_bits(self.level_bits.load(Ordering::Relaxed))
    }
}

fn run_loopback_thread(level_bits: Arc<AtomicU32>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        loop {
            if let Err(_) = capture_loop(&level_bits) {
                level_bits.store(0.0f32.to_bits(), Ordering::Relaxed);
                thread::sleep(Duration::from_secs(2));
            }
        }
    }
}

unsafe fn capture_loop(level_bits: &Arc<AtomicU32>) -> windows::core::Result<()> {
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let audio_client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;

        let mix_format = audio_client.GetMixFormat()?;
        let channels = (*mix_format).nChannels as usize;
        let bits_per_sample = (*mix_format).wBitsPerSample;

        // 100ms buffer in 100-ns units
        audio_client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_LOOPBACK,
            1_000_000,
            0,
            mix_format,
            None,
        )?;
        CoTaskMemFree(Some(mix_format as *const _));

        let capture_client: IAudioCaptureClient = audio_client.GetService()?;
        audio_client.Start()?;

        let mut smooth = 0.0f32;
        loop {
            thread::sleep(Duration::from_millis(16));
            let mut packet_len = capture_client.GetNextPacketSize()?;
            let mut peak = 0.0f32;
            while packet_len > 0 {
                let mut data_ptr = std::ptr::null_mut();
                let mut num_frames = 0u32;
                let mut flags = 0u32;
                capture_client.GetBuffer(
                    &mut data_ptr,
                    &mut num_frames,
                    &mut flags,
                    None,
                    None,
                )?;

                if !data_ptr.is_null() && num_frames > 0 && (flags & 0x2) == 0 {
                    let samples = num_frames as usize * channels.max(1);
                    if bits_per_sample == 32 {
                        let slice = std::slice::from_raw_parts(data_ptr as *const f32, samples);
                        for &s in slice {
                            let a = s.abs();
                            if a > peak {
                                peak = a;
                            }
                        }
                    } else if bits_per_sample == 16 {
                        let slice = std::slice::from_raw_parts(data_ptr as *const i16, samples);
                        for &s in slice {
                            let a = (s as f32 / 32768.0).abs();
                            if a > peak {
                                peak = a;
                            }
                        }
                    }
                }
                capture_client.ReleaseBuffer(num_frames)?;
                packet_len = capture_client.GetNextPacketSize()?;
            }

            // Fast attack, smooth decay
            if peak > smooth {
                smooth = smooth * 0.35 + peak * 0.65;
            } else {
                smooth = smooth * 0.86 + peak * 0.14;
            }
            level_bits.store(smooth.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        }
    }
}
