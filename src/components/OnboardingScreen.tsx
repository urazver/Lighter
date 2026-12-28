import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { ArrowLeft, Check, Cpu, RefreshCw, Sparkles, Usb } from 'lucide-react';
import { DiscoveredDevice } from '../types';
import { dict, Lang } from '../i18n';
import { OpenRgbBanner } from './OpenRgbBanner';

interface OnboardingScreenProps {
  lang: Lang;
  onChangeLang: (lang: Lang) => void;
  onSkipNoDevice: () => void;
  onConnectDevice: (dev: DiscoveredDevice, customName: string) => void;
}

export function OnboardingScreen({
  lang,
  onChangeLang,
  onSkipNoDevice,
  onConnectDevice,
}: OnboardingScreenProps) {
  const t = dict[lang];
  const [step, setStep] = useState<'ask' | 'scan'>('ask');
  const [scanning, setScanning] = useState(false);
  const [devices, setDevices] = useState<DiscoveredDevice[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [customName, setCustomName] = useState('');
  const [testingId, setTestingId] = useState<string | null>(null);
  const [testPulseUi, setTestPulseUi] = useState(false);
  const [openrgbRunning, setOpenrgbRunning] = useState(false);

  const runScan = async () => {
    setStep('scan');
    setScanning(true);
    try {
      const [list, orgb] = await Promise.all([
        invoke<DiscoveredDevice[]>('scan_devices_cmd'),
        invoke<boolean>('check_openrgb_status_cmd'),
      ]);
      setOpenrgbRunning(orgb);
      setDevices(list);
      if (list.length > 0) {
        setSelectedId(list[0].id);
        setCustomName(list[0].name);
      } else {
        setSelectedId(null);
      }
    } finally {
      setScanning(false);
    }
  };

  const handleTest = async (dev: DiscoveredDevice) => {
    setTestingId(dev.id);
    setTestPulseUi(true);
    try {
      await invoke('test_device_cmd', { protocol: dev.protocol, path: dev.path });
    } catch (e) {
      console.error(e);
    } finally {
      setTestingId(null);
      setTestPulseUi(false);
    }
  };

  const selectedDev = devices.find((d) => d.id === selectedId) || null;

  return (
    <div
      style={{
        flex: 1,
        display: 'flex',
        flexDirection: 'column',
        alignItems: 'center',
        justifyContent: 'center',
        padding: 32,
        position: 'relative',
      }}
    >
      {/* Language pill top-right */}
      <div style={{ position: 'absolute', top: 20, right: 24, display: 'flex', gap: 6 }}>
        {(['ru', 'en'] as Lang[]).map((l) => (
          <button
            key={l}
            onClick={() => onChangeLang(l)}
            style={{
              padding: '5px 11px',
              borderRadius: 8,
              border: '1px solid var(--border-subtle)',
              background: lang === l ? 'var(--bg-control)' : 'transparent',
              color: lang === l ? 'var(--text-primary)' : 'var(--text-muted)',
              fontSize: 12,
              fontWeight: 500,
              cursor: 'pointer',
            }}
          >
            {l.toUpperCase()}
          </button>
        ))}
      </div>

      {step === 'ask' ? (
        <div
          className="card"
          style={{
            width: '100%',
            maxWidth: 480,
            padding: 32,
            textAlign: 'center',
            display: 'flex',
            flexDirection: 'column',
            alignItems: 'center',
            gap: 18,
          }}
        >
          <div
            style={{
              width: 56,
              height: 56,
              borderRadius: 16,
              background: 'var(--accent-soft)',
              border: '1px solid rgba(255, 106, 0, 0.25)',
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
              color: 'var(--accent)',
            }}
          >
            <Usb size={26} />
          </div>
          <div>
            <h1 style={{ margin: '0 0 8px', fontSize: 22, fontWeight: 600 }}>
              {t.onboardingTitle}
            </h1>
            <p style={{ margin: 0, color: 'var(--text-secondary)', lineHeight: 1.5, fontSize: 13.5 }}>
              {t.onboardingSubtitle}
            </p>
          </div>
          <div style={{ display: 'flex', gap: 10, width: '100%', marginTop: 6 }}>
            <button className="btn-secondary" style={{ flex: 1, padding: '11px 16px' }} onClick={onSkipNoDevice}>
              {t.noLater}
            </button>
            <button className="btn-primary" style={{ flex: 1, padding: '11px 16px' }} onClick={runScan}>
              {t.yesConnected}
            </button>
          </div>
        </div>
      ) : (
        <div
          className="card"
          style={{
            width: '100%',
            maxWidth: 560,
            padding: 26,
            display: 'flex',
            flexDirection: 'column',
            gap: 16,
            boxShadow: testPulseUi ? '0 0 42px rgba(255, 106, 0, 0.28)' : 'none',
            borderColor: testPulseUi ? 'rgba(255, 106, 0, 0.6)' : 'var(--border-subtle)',
            transition: 'box-shadow 0.35s ease, border-color 0.35s ease',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
            <button className="btn-secondary" style={{ padding: '6px 12px' }} onClick={() => setStep('ask')}>
              <ArrowLeft size={14} />
              {t.back}
            </button>
            <button className="btn-secondary" style={{ padding: '6px 12px' }} onClick={runScan} disabled={scanning}>
              <RefreshCw size={14} className={scanning ? 'spin' : ''} />
              {t.rescan}
            </button>
          </div>

          <p style={{ margin: 0, fontSize: 13, color: 'var(--text-secondary)' }}>{t.selectDeviceHint}</p>

          {!scanning && <OpenRgbBanner lang={lang} running={openrgbRunning} />}

          {scanning ? (
            <div style={{ padding: 36, textAlign: 'center', color: 'var(--text-secondary)' }}>
              {t.scanning}
            </div>
          ) : devices.length === 0 ? (
            <div
              style={{
                padding: 28,
                textAlign: 'center',
                background: 'var(--bg-elevated)',
                borderRadius: 12,
                border: '1px solid var(--border-subtle)',
              }}
            >
              <div style={{ fontWeight: 500, marginBottom: 6 }}>{t.noDevicesFound}</div>
              <div style={{ fontSize: 12.5, color: 'var(--text-muted)' }}>{t.noDevicesHint}</div>
            </div>
          ) : (
            <div style={{ display: 'flex', flexDirection: 'column', gap: 8, maxHeight: 220, overflowY: 'auto' }}>
              {devices.map((dev) => {
                const active = dev.id === selectedId;
                const isTesting = testingId === dev.id;
                return (
                  <div
                    key={dev.id}
                    onClick={() => {
                      setSelectedId(dev.id);
                      setCustomName(dev.name);
                    }}
                    style={{
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'space-between',
                      padding: '12px 14px',
                      borderRadius: 12,
                      background: active ? 'var(--bg-control)' : 'var(--bg-elevated)',
                      border: `1px solid ${active ? 'var(--accent)' : 'var(--border-subtle)'}`,
                      cursor: 'pointer',
                      transition: 'border-color 0.15s ease, background 0.15s ease',
                    }}
                  >
                    <div style={{ display: 'flex', alignItems: 'center', gap: 12 }}>
                      <div
                        style={{
                          width: 34,
                          height: 34,
                          borderRadius: 9,
                          background: active ? 'var(--accent-soft)' : 'rgba(255,255,255,0.04)',
                          color: active ? 'var(--accent)' : 'var(--text-secondary)',
                          display: 'flex',
                          alignItems: 'center',
                          justifyContent: 'center',
                        }}
                      >
                        <Cpu size={17} />
                      </div>
                      <div>
                        <div style={{ fontWeight: 500, fontSize: 13.5 }}>{dev.name}</div>
                        <div className="mono" style={{ fontSize: 11.5, color: 'var(--text-muted)' }}>
                          {dev.details}
                        </div>
                      </div>
                    </div>

                    <button
                      className="btn-secondary"
                      style={{
                        padding: '6px 12px',
                        borderColor: isTesting ? 'var(--accent)' : undefined,
                        color: isTesting ? 'var(--accent)' : undefined,
                      }}
                      onClick={(e) => {
                        e.stopPropagation();
                        handleTest(dev);
                      }}
                      disabled={testingId !== null}
                    >
                      <Sparkles size={13} />
                      {isTesting ? t.testingBtn : t.testBtn}
                    </button>
                  </div>
                );
              })}
            </div>
          )}

          {selectedDev && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: 10, marginTop: 4 }}>
              <label style={{ fontSize: 12.5, color: 'var(--text-secondary)' }}>
                {t.deviceNameLabel}
              </label>
              <input
                className="ra-input"
                value={customName}
                onChange={(e) => setCustomName(e.target.value)}
                placeholder={selectedDev.name}
              />
              <button
                className="btn-primary"
                style={{ width: '100%', padding: '11px 16px', marginTop: 4 }}
                onClick={() => onConnectDevice(selectedDev, customName.trim() || selectedDev.name)}
              >
                <Check size={16} />
                {t.connectAndContinue}
              </button>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
