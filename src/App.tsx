import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { check, Update } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';
import { Cpu, Download, Layers, Settings, Sun } from 'lucide-react';
import { AppStateConfig, DeviceConfig, DiscoveredDevice, LedPoint, MonitorInfo, SideCounts } from './types';
import { dict, Lang } from './i18n';
import { TitleBar } from './components/TitleBar';
import { OnboardingScreen } from './components/OnboardingScreen';
import { HomeView } from './components/HomeView';
import { DevicesView } from './components/DevicesView';
import { ProfilesView } from './components/ProfilesView';
import { SettingsView } from './components/SettingsView';

type Tab = 'lighting' | 'devices' | 'profiles' | 'settings';

export function App() {
  const [state, setState] = useState<AppStateConfig | null>(null);
  const [monitors, setMonitors] = useState<MonitorInfo[]>([]);
  const [previewColors, setPreviewColors] = useState<Record<string, number[][]>>({});
  const [fps, setFps] = useState<number>(0);
  const [activeTab, setActiveTab] = useState<Tab>('lighting');
  const [showOnboarding, setShowOnboarding] = useState(false);
  const [pendingUpdate, setPendingUpdate] = useState<Update | null>(null);
  const [updating, setUpdating] = useState(false);

  useEffect(() => {
    invoke<AppStateConfig>('get_app_state').then((cfg) => {
      setState(cfg);
      setShowOnboarding(!cfg.onboarded);
    });
    invoke<MonitorInfo[]>('get_monitors_cmd').then(setMonitors);

    check()
      .then((upd) => {
        if (upd) setPendingUpdate(upd);
      })
      .catch(() => {});

    const unlistenPreview = listen<Record<string, number[][]>>('led-preview', (ev) => {
      setPreviewColors(ev.payload);
    });
    const unlistenFps = listen<number>('engine-fps', (ev) => {
      setFps(ev.payload);
    });
    const unlistenState = listen<AppStateConfig>('state-updated', (ev) => {
      setState(ev.payload);
    });

    return () => {
      unlistenPreview.then((u) => u());
      unlistenFps.then((u) => u());
      unlistenState.then((u) => u());
    };
  }, []);

  const updateState = (next: AppStateConfig) => {
    setState(next);
    invoke('update_app_state', { newState: next });
  };

  if (!state) {
    return null;
  }

  const lang: Lang = state.settings.language;
  const t = dict[lang];

  const handleConnectFromOnboarding = async (dev: DiscoveredDevice, customName: string) => {
    const count = dev.ledCountHint || 60;
    const preset =
      dev.protocol === 'openrgb_sdk' ||
      dev.protocol === 'lamp_array' ||
      dev.protocol === 'kingston_fury_ddr5'
        ? 'line_bottom'
        : 'monitor';
    const pts = await invoke<LedPoint[]>('generate_led_layout_cmd', {
      count,
      preset,
    });
    const sides = await invoke<SideCounts>('default_sides_cmd', { count, preset });
    const newDev: DeviceConfig = {
      id: `dev-${Date.now()}`,
      name: customName,
      protocol: dev.protocol,
      path: dev.path,
      enabled: true,
      ledCount: count,
      layoutPreset: preset,
      startCorner: 'bottom_left',
      direction: 'cw',
      sides,
      ledPoints: pts,
      modeConfig: structuredClone(state.globalMode),
    };
    const next: AppStateConfig = {
      ...state,
      onboarded: true,
      hasDevice: true,
      selectedDeviceId: newDev.id,
      devices: [...state.devices, newDev],
    };
    updateState(next);
    setShowOnboarding(false);
    setActiveTab('lighting');
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', width: '100%', height: '100%' }}>
      <TitleBar
        hasDevice={state.hasDevice}
        deviceCount={state.devices.length}
        fps={fps}
        language={lang}
      />

      {showOnboarding ? (
        <OnboardingScreen
          lang={lang}
          onChangeLang={(l) => updateState({ ...state, settings: { ...state.settings, language: l } })}
          onSkipNoDevice={() => {
            updateState({ ...state, onboarded: true, hasDevice: false });
            setShowOnboarding(false);
          }}
          onConnectDevice={handleConnectFromOnboarding}
        />
      ) : (
        <div style={{ display: 'flex', flex: 1, minHeight: 0 }}>
          {/* Left Sidebar (shown when configured, or dimmed when no device) */}
          <aside
            style={{
              width: 224,
              background: 'var(--bg-surface)',
              borderRight: '1px solid var(--border-subtle)',
              padding: '16px 12px',
              display: 'flex',
              flexDirection: 'column',
              gap: 6,
              opacity: state.hasDevice ? 1 : 0.45,
              pointerEvents: state.hasDevice ? 'auto' : 'none',
            }}
          >
            {(
              [
                { id: 'lighting', label: t.navLighting, icon: Sun },
                { id: 'devices', label: t.navDevices, icon: Cpu },
                { id: 'profiles', label: t.navProfiles, icon: Layers },
                { id: 'settings', label: t.navSettings, icon: Settings },
              ] as const
            ).map((item) => {
              const Icon = item.icon;
              const active = activeTab === item.id;
              return (
                <button
                  key={item.id}
                  onClick={() => setActiveTab(item.id)}
                  style={{
                    display: 'flex',
                    alignItems: 'center',
                    gap: 10,
                    padding: '10px 12px',
                    borderRadius: 10,
                    border: 'none',
                    background: active ? 'var(--bg-control)' : 'transparent',
                    color: active ? 'var(--text-primary)' : 'var(--text-secondary)',
                    fontWeight: active ? 600 : 500,
                    fontSize: 13.5,
                    cursor: 'pointer',
                    textAlign: 'left',
                    transition: 'background 0.15s ease, color 0.15s ease',
                  }}
                >
                  <Icon size={17} color={active ? '#ff6a00' : 'currentColor'} />
                  {item.label}
                </button>
              );
            })}

            {pendingUpdate && (
              <button
                onClick={async () => {
                  if (updating) return;
                  setUpdating(true);
                  try {
                    await pendingUpdate.downloadAndInstall();
                    await relaunch();
                  } catch {
                    setUpdating(false);
                  }
                }}
                disabled={updating}
                style={{
                  marginTop: 'auto',
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'center',
                  gap: 8,
                  padding: '10px 12px',
                  borderRadius: 10,
                  border: '1px solid rgba(255, 106, 0, 0.45)',
                  background: 'var(--accent-soft)',
                  color: 'var(--accent)',
                  fontWeight: 600,
                  fontSize: 13,
                  cursor: updating ? 'wait' : 'pointer',
                  pointerEvents: 'auto',
                }}
              >
                <Download size={15} />
                {updating ? t.sidebarUpdating : `${t.sidebarUpdateBtn} v${pendingUpdate.version}`}
              </button>
            )}
          </aside>

          {/* Main Content Area */}
          <main style={{ flex: 1, padding: 20, minWidth: 0, minHeight: 0 }}>
            {activeTab === 'lighting' && (
              <HomeView
                state={state}
                monitors={monitors}
                previewColors={previewColors}
                onUpdateState={updateState}
                onOpenDiscovery={() => setShowOnboarding(true)}
              />
            )}
            {activeTab === 'devices' && (
              <DevicesView state={state} onUpdateState={updateState} />
            )}
            {activeTab === 'profiles' && (
              <ProfilesView state={state} onUpdateState={updateState} />
            )}
            {activeTab === 'settings' && (
              <SettingsView state={state} onUpdateState={updateState} />
            )}
          </main>
        </div>
      )}
    </div>
  );
}

export default App;
