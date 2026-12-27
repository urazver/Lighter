import { useRef, useState } from 'react';
import {
  Activity,
  BookmarkPlus,
  Clock,
  Monitor,
  Palette,
  Plus,
  Power,
  Search,
  Sparkles,
  Sun,
  Trash2,
  Volume2,
} from 'lucide-react';
import {
  AppStateConfig,
  DeviceModeConfig,
  MonitorInfo,
  MonitorLayoutItem,
} from '../types';
import { dict, Lang } from '../i18n';
import { LivePreviewStage } from './LivePreviewStage';

interface HomeViewProps {
  state: AppStateConfig;
  monitors: MonitorInfo[];
  previewColors: Record<string, number[][]>;
  onUpdateState: (next: AppStateConfig) => void;
  onOpenDiscovery: () => void;
}

const SWATCHES = ['#FF6A00', '#FFFFFF', '#FFD2A0', '#3B82F6', '#10B981', '#EC4899', '#8B5CF6', '#EF4444'];

function SliderRow({
  label,
  value,
  min = 0,
  max = 100,
  unit = '%',
  onChange,
}: {
  label: string;
  value: number;
  min?: number;
  max?: number;
  unit?: string;
  onChange: (val: number) => void;
}) {
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 7 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 13 }}>
        <span style={{ color: 'var(--text-secondary)' }}>{label}</span>
        <span className="tabular" style={{ color: 'var(--text-primary)', fontWeight: 500 }}>
          {value}
          {unit}
        </span>
      </div>
      <input
        type="range"
        className="ra-slider"
        min={min}
        max={max}
        value={value}
        onChange={(e) => onChange(Number(e.target.value))}
      />
    </div>
  );
}

export function HomeView({
  state,
  monitors,
  previewColors,
  onUpdateState,
  onOpenDiscovery,
}: HomeViewProps) {
  const lang: Lang = state.settings.language;
  const t = dict[lang];
  const [presetName, setPresetName] = useState('');
  const dragMonRef = useRef<{ id: string; startX: number; startY: number; origX: number; origY: number } | null>(null);
  const monCanvasRef = useRef<HTMLDivElement | null>(null);

  const isDisabled = !state.hasDevice || state.devices.length === 0;

  const activeDev =
    state.devices.find((d) => d.id === state.selectedDeviceId) || state.devices[0] || null;

  const modeCfg: DeviceModeConfig =
    state.controlAll || !activeDev ? state.globalMode : activeDev.modeConfig;

  const patchMode = (updater: (prev: DeviceModeConfig) => DeviceModeConfig) => {
    if (isDisabled) return;
    if (state.controlAll || !activeDev) {
      onUpdateState({
        ...state,
        globalMode: updater(state.globalMode),
      });
    } else {
      onUpdateState({
        ...state,
        devices: state.devices.map((d) =>
          d.id === activeDev.id ? { ...d, modeConfig: updater(d.modeConfig) } : d,
        ),
      });
    }
  };

  // Ensure monitors list is populated from Windows monitors
  const currentMonitors: MonitorLayoutItem[] =
    modeCfg.ambient.monitors.length > 0
      ? modeCfg.ambient.monitors
      : monitors.map((m, idx) => ({
          monitorId: m.id,
          name: m.name,
          enabled: m.isPrimary || idx === 0,
          x: 0.12 + idx * 0.36,
          y: 0.18,
          width: monitors.length > 1 ? 0.34 : 0.72,
          height: 0.62,
        }));

  const updateMonitors = (nextMons: MonitorLayoutItem[]) => {
    patchMode((m) => ({
      ...m,
      ambient: { ...m.ambient, monitors: nextMons },
    }));
  };

  const handleMonPointerMove = (e: React.PointerEvent) => {
    if (!dragMonRef.current || !monCanvasRef.current) return;
    const rect = monCanvasRef.current.getBoundingClientRect();
    const dx = (e.clientX - dragMonRef.current.startX) / rect.width;
    const dy = (e.clientY - dragMonRef.current.startY) / rect.height;
    const targetId = dragMonRef.current.id;
    const nx = Math.max(0.02, Math.min(0.75, dragMonRef.current.origX + dx));
    const ny = Math.max(0.05, Math.min(0.72, dragMonRef.current.origY + dy));
    updateMonitors(
      currentMonitors.map((m) => (m.monitorId === targetId ? { ...m, x: nx, y: ny } : m)),
    );
  };

  const previewDev = activeDev;
  const liveCols = previewDev ? previewColors[previewDev.id] || [] : [];

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 16, height: '100%' }}>
      {/* Disabled-state top banner */}
      {isDisabled && (
        <div
          className="card"
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            gap: 16,
            borderColor: 'rgba(255, 106, 0, 0.35)',
            background: 'linear-gradient(90deg, rgba(255,106,0,0.08) 0%, var(--bg-surface) 60%)',
          }}
        >
          <div>
            <div style={{ fontWeight: 600, fontSize: 15, marginBottom: 4 }}>{t.noDeviceBannerTitle}</div>
            <div style={{ fontSize: 13, color: 'var(--text-secondary)' }}>{t.noDeviceBannerDesc}</div>
          </div>
          <div style={{ display: 'flex', alignItems: 'center', gap: 10, flexShrink: 0 }}>
            <div style={{ display: 'flex', gap: 4, background: 'var(--bg-elevated)', padding: 3, borderRadius: 9 }}>
              {(['ru', 'en'] as Lang[]).map((l) => (
                <button
                  key={l}
                  onClick={() =>
                    onUpdateState({ ...state, settings: { ...state.settings, language: l } })
                  }
                  style={{
                    padding: '5px 10px',
                    borderRadius: 7,
                    border: 'none',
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
            <button className="btn-primary" onClick={onOpenDiscovery}>
              <Search size={15} />
              {t.findDeviceBtn}
            </button>
          </div>
        </div>
      )}

      {/* Main controls container (disabled if no device) */}
      <div
        style={{
          display: 'flex',
          flexDirection: 'column',
          gap: 16,
          flex: 1,
          overflowY: 'auto',
          paddingRight: 4,
          opacity: isDisabled ? 0.38 : 1,
          pointerEvents: isDisabled ? 'none' : 'auto',
          filter: isDisabled ? 'grayscale(0.35)' : 'none',
        }}
      >
        {/* Top bar: Device selector + Device text + Master Power */}
        <div
          className="card"
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            gap: 12,
            padding: '14px 18px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: 12, flexWrap: 'wrap' }}>
            <span style={{ fontSize: 12.5, color: 'var(--text-muted)' }}>{t.devicePrefix}:</span>
            <span style={{ fontWeight: 600, fontSize: 14 }}>
              {state.controlAll
                ? `${t.allDevices} (${state.devices.length})`
                : activeDev?.name || '—'}
            </span>

            {state.devices.length > 1 && (
              <div
                style={{
                  display: 'flex',
                  gap: 4,
                  background: 'var(--bg-elevated)',
                  padding: 3,
                  borderRadius: 9,
                  border: '1px solid var(--border-subtle)',
                }}
              >
                <button
                  onClick={() => onUpdateState({ ...state, controlAll: true })}
                  style={{
                    padding: '4px 10px',
                    borderRadius: 7,
                    border: 'none',
                    background: state.controlAll ? 'var(--bg-control)' : 'transparent',
                    color: state.controlAll ? 'var(--text-primary)' : 'var(--text-secondary)',
                    fontSize: 12,
                    cursor: 'pointer',
                  }}
                >
                  {t.allDevices}
                </button>
                {state.devices.map((d) => {
                  const sel = !state.controlAll && activeDev?.id === d.id;
                  return (
                    <button
                      key={d.id}
                      onClick={() =>
                        onUpdateState({ ...state, controlAll: false, selectedDeviceId: d.id })
                      }
                      style={{
                        padding: '4px 10px',
                        borderRadius: 7,
                        border: 'none',
                        background: sel ? 'var(--bg-control)' : 'transparent',
                        color: sel ? 'var(--text-primary)' : 'var(--text-secondary)',
                        fontSize: 12,
                        cursor: 'pointer',
                      }}
                    >
                      {d.name}
                    </button>
                  );
                })}
              </div>
            )}
          </div>

          <button
            onClick={() => patchMode((m) => ({ ...m, power: !m.power }))}
            style={{
              display: 'inline-flex',
              alignItems: 'center',
              gap: 8,
              padding: '8px 16px',
              borderRadius: 99,
              border: `1px solid ${modeCfg.power ? 'var(--accent)' : 'var(--border-strong)'}`,
              background: modeCfg.power ? 'var(--accent-soft)' : 'var(--bg-elevated)',
              color: modeCfg.power ? 'var(--accent)' : 'var(--text-secondary)',
              fontWeight: 600,
              fontSize: 13,
              cursor: 'pointer',
            }}
          >
            <Power size={15} />
            {modeCfg.power ? t.powerOn : t.powerOff}
          </button>
        </div>

        {/* Live Visual Stage */}
        {previewDev && (
          <LivePreviewStage
            monitors={currentMonitors}
            ledPoints={previewDev.ledPoints}
            colors={liveCols}
            power={modeCfg.power}
          />
        )}

        {/* Mode Multi-button */}
        <div
          style={{
            display: 'grid',
            gridTemplateColumns: 'repeat(3, 1fr)',
            gap: 6,
            background: 'var(--bg-surface)',
            padding: 5,
            borderRadius: 14,
            border: '1px solid var(--border-subtle)',
          }}
        >
          {(
            [
              { id: 'ambient', label: t.modeAmbient, icon: Monitor },
              { id: 'static', label: t.modeStatic, icon: Sun },
              { id: 'animation', label: t.modeAnimation, icon: Sparkles },
            ] as const
          ).map((item) => {
            const Icon = item.icon;
            const active = modeCfg.mode === item.id;
            return (
              <button
                key={item.id}
                onClick={() => patchMode((m) => ({ ...m, mode: item.id }))}
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'center',
                  gap: 8,
                  padding: '10px 14px',
                  borderRadius: 10,
                  border: 'none',
                  background: active ? 'var(--bg-control)' : 'transparent',
                  color: active ? 'var(--text-primary)' : 'var(--text-secondary)',
                  fontWeight: active ? 600 : 500,
                  fontSize: 13.5,
                  cursor: 'pointer',
                  boxShadow: active ? 'inset 0 0 0 1px rgba(255,255,255,0.08)' : 'none',
                  transition: 'all 0.15s ease',
                }}
              >
                <Icon size={16} color={active ? '#ff6a00' : 'currentColor'} />
                {item.label}
              </button>
            );
          })}
        </div>

        {/* Mode-specific Controls */}
        {modeCfg.mode === 'ambient' && (
          <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 14 }}>
            <div className="card" style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
              <SliderRow
                label={t.brightness}
                value={modeCfg.ambient.brightness}
                onChange={(v) =>
                  patchMode((m) => ({ ...m, ambient: { ...m.ambient, brightness: v } }))
                }
              />
              <SliderRow
                label={t.smoothness}
                value={modeCfg.ambient.smoothness}
                onChange={(v) =>
                  patchMode((m) => ({ ...m, ambient: { ...m.ambient, smoothness: v } }))
                }
              />
              <SliderRow
                label={t.zoneDepth}
                value={modeCfg.ambient.zoneDepth}
                min={5}
                max={50}
                onChange={(v) =>
                  patchMode((m) => ({ ...m, ambient: { ...m.ambient, zoneDepth: v } }))
                }
              />
              <SliderRow
                label={t.saturation}
                value={modeCfg.ambient.saturation}
                min={50}
                max={200}
                onChange={(v) =>
                  patchMode((m) => ({ ...m, ambient: { ...m.ambient, saturation: v } }))
                }
              />
              <SliderRow
                label={t.ambientFloor}
                value={modeCfg.ambient.ambientFloor ?? 4}
                min={0}
                max={25}
                onChange={(v) =>
                  patchMode((m) => ({ ...m, ambient: { ...m.ambient, ambientFloor: v } }))
                }
              />
            </div>

            <div className="card" style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
              {/* USB Refresh Speed Mode */}
              <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
                <span style={{ fontSize: 12.5, color: 'var(--text-secondary)' }}>{t.hidSpeedLabel}</span>
                <div style={{ display: 'flex', gap: 6, background: 'var(--bg-elevated)', padding: 3, borderRadius: 9 }}>
                  {[
                    { pkts: 1, label: t.hidSpeedFast },
                    { pkts: 2, label: t.hidSpeedDetail },
                  ].map((opt) => {
                    const active = (modeCfg.ambient.maxHidPackets ?? 1) === opt.pkts;
                    return (
                      <button
                        key={opt.pkts}
                        onClick={() =>
                          patchMode((m) => ({
                            ...m,
                            ambient: { ...m.ambient, maxHidPackets: opt.pkts },
                          }))
                        }
                        style={{
                          flex: 1,
                          padding: '6px 8px',
                          borderRadius: 7,
                          border: 'none',
                          background: active ? 'var(--bg-control)' : 'transparent',
                          color: active ? 'var(--text-primary)' : 'var(--text-muted)',
                          fontSize: 11.5,
                          fontWeight: active ? 600 : 500,
                          cursor: 'pointer',
                        }}
                      >
                        {opt.label}
                      </button>
                    );
                  })}
                </div>
              </div>

              {/* Black Bar Removal */}
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                <span style={{ fontSize: 12.5, color: 'var(--text-secondary)' }}>{t.blackBarRemoval}</span>
                <button
                  className={`ra-switch ${(modeCfg.ambient.blackBarRemoval ?? true) ? 'on' : ''}`}
                  onClick={() =>
                    patchMode((m) => ({
                      ...m,
                      ambient: { ...m.ambient, blackBarRemoval: !(m.ambient.blackBarRemoval ?? true) },
                    }))
                  }
                >
                  <span className="ra-switch-thumb" />
                </button>
              </div>

              {/* White Balance R / G / B */}
              <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
                <span style={{ fontSize: 12.5, color: 'var(--text-secondary)' }}>{t.whiteBalance}</span>
                <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: 8 }}>
                  {(
                    [
                      { key: 'whiteBalanceR', label: 'R', color: '#ef4444' },
                      { key: 'whiteBalanceG', label: 'G', color: '#22c55e' },
                      { key: 'whiteBalanceB', label: 'B', color: '#3b82f6' },
                    ] as const
                  ).map((ch) => (
                    <div key={ch.key} style={{ display: 'flex', flexDirection: 'column', gap: 3 }}>
                      <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11 }}>
                        <span style={{ color: ch.color, fontWeight: 600 }}>{ch.label}</span>
                        <span className="tabular">{modeCfg.ambient[ch.key] ?? 100}%</span>
                      </div>
                      <input
                        type="range"
                        className="ra-slider"
                        min={50}
                        max={100}
                        value={modeCfg.ambient[ch.key] ?? 100}
                        onChange={(e) =>
                          patchMode((m) => ({
                            ...m,
                            ambient: { ...m.ambient, [ch.key]: Number(e.target.value) },
                          }))
                        }
                      />
                    </div>
                  ))}
                </div>
              </div>

              <div style={{ fontWeight: 600, fontSize: 13.5, marginTop: 2 }}>{t.presetsTitle}</div>
              <div style={{ display: 'flex', flexWrap: 'wrap', gap: 6 }}>
                {modeCfg.ambient.presets.map((p) => {
                  const active = modeCfg.ambient.activePresetId === p.id;
                  return (
                    <div
                      key={p.id}
                      style={{
                        display: 'inline-flex',
                        alignItems: 'center',
                        gap: 6,
                        padding: '6px 10px',
                        borderRadius: 9,
                        background: active ? 'var(--accent-soft)' : 'var(--bg-elevated)',
                        border: `1px solid ${active ? 'var(--accent)' : 'var(--border-subtle)'}`,
                        cursor: 'pointer',
                        fontSize: 12.5,
                      }}
                      onClick={() =>
                        patchMode((m) => ({
                          ...m,
                          ambient: {
                            ...m.ambient,
                            activePresetId: p.id,
                            brightness: p.brightness,
                            smoothness: p.smoothness,
                            zoneDepth: p.zoneDepth,
                            saturation: p.saturation,
                          },
                        }))
                      }
                    >
                      <span>{p.name}</span>
                      {modeCfg.ambient.presets.length > 1 && (
                        <Trash2
                          size={12}
                          style={{ opacity: 0.6 }}
                          onClick={(e) => {
                            e.stopPropagation();
                            patchMode((m) => ({
                              ...m,
                              ambient: {
                                ...m.ambient,
                                presets: m.ambient.presets.filter((x) => x.id !== p.id),
                              },
                            }));
                          }}
                        />
                      )}
                    </div>
                  );
                })}
              </div>
              <div style={{ display: 'flex', gap: 8, marginTop: 'auto' }}>
                <input
                  className="ra-input"
                  style={{ flex: 1 }}
                  value={presetName}
                  onChange={(e) => setPresetName(e.target.value)}
                  placeholder={t.presetNamePlaceholder}
                />
                <button
                  className="btn-secondary"
                  disabled={!presetName.trim()}
                  onClick={() => {
                    const id = `preset-${Date.now()}`;
                    patchMode((m) => ({
                      ...m,
                      ambient: {
                        ...m.ambient,
                        activePresetId: id,
                        presets: [
                          ...m.ambient.presets,
                          {
                            id,
                            name: presetName.trim(),
                            brightness: m.ambient.brightness,
                            smoothness: m.ambient.smoothness,
                            zoneDepth: m.ambient.zoneDepth,
                            saturation: m.ambient.saturation,
                          },
                        ],
                      },
                    }));
                    setPresetName('');
                  }}
                >
                  <BookmarkPlus size={14} />
                  {t.savePreset}
                </button>
              </div>
            </div>

            {/* Multi-monitor positioning */}
            <div className="card" style={{ gridColumn: '1 / -1', display: 'flex', flexDirection: 'column', gap: 10 }}>
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: 8 }}>
                <div>
                  <div style={{ fontWeight: 600, fontSize: 13.5 }}>{t.monitorsTitle}</div>
                  <div style={{ fontSize: 12, color: 'var(--text-muted)' }}>{t.monitorsHint}</div>
                </div>
                <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap' }}>
                  {currentMonitors.map((m) => (
                    <button
                      key={m.monitorId}
                      onClick={() =>
                        updateMonitors(
                          currentMonitors.map((x) =>
                            x.monitorId === m.monitorId ? { ...x, enabled: !x.enabled } : x,
                          ),
                        )
                      }
                      style={{
                        padding: '5px 10px',
                        borderRadius: 8,
                        border: `1px solid ${m.enabled ? 'var(--accent)' : 'var(--border-subtle)'}`,
                        background: m.enabled ? 'var(--accent-soft)' : 'var(--bg-elevated)',
                        color: m.enabled ? 'var(--text-primary)' : 'var(--text-muted)',
                        fontSize: 12,
                        cursor: 'pointer',
                      }}
                    >
                      {m.name}
                    </button>
                  ))}
                </div>
              </div>

              <div
                ref={monCanvasRef}
                onPointerMove={handleMonPointerMove}
                onPointerUp={() => {
                  dragMonRef.current = null;
                }}
                onPointerLeave={() => {
                  dragMonRef.current = null;
                }}
                style={{
                  position: 'relative',
                  height: 150,
                  borderRadius: 12,
                  background: 'var(--bg-root)',
                  border: '1px dashed var(--border-strong)',
                  overflow: 'hidden',
                }}
              >
                {currentMonitors.map((m) => (
                  <div
                    key={m.monitorId}
                    onPointerDown={(e) => {
                      dragMonRef.current = {
                        id: m.monitorId,
                        startX: e.clientX,
                        startY: e.clientY,
                        origX: m.x,
                        origY: m.y,
                      };
                    }}
                    style={{
                      position: 'absolute',
                      left: `${m.x * 100}%`,
                      top: `${m.y * 100}%`,
                      width: `${m.width * 100}%`,
                      height: `${m.height * 100}%`,
                      borderRadius: 8,
                      background: m.enabled ? 'var(--bg-control)' : 'var(--bg-surface)',
                      border: `1px solid ${m.enabled ? 'var(--accent)' : 'var(--border-subtle)'}`,
                      opacity: m.enabled ? 1 : 0.45,
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'center',
                      fontSize: 11.5,
                      cursor: 'grab',
                      padding: 6,
                      textAlign: 'center',
                    }}
                  >
                    {m.name}
                  </div>
                ))}
              </div>
            </div>
          </div>
        )}

        {modeCfg.mode === 'static' && (
          <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 14 }}>
            <div className="card" style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
              <div style={{ fontWeight: 600, fontSize: 13.5 }}>{t.colorTitle}</div>
              <div style={{ display: 'flex', alignItems: 'center', gap: 12 }}>
                <input
                  type="color"
                  value={modeCfg.staticCfg.color}
                  onChange={(e) =>
                    patchMode((m) => ({
                      ...m,
                      staticCfg: { ...m.staticCfg, color: e.target.value.toUpperCase() },
                    }))
                  }
                  style={{
                    width: 48,
                    height: 48,
                    border: 'none',
                    borderRadius: 12,
                    background: 'transparent',
                    cursor: 'pointer',
                  }}
                />
                <input
                  className="ra-input mono"
                  style={{ width: 110 }}
                  value={modeCfg.staticCfg.color}
                  onChange={(e) =>
                    patchMode((m) => ({
                      ...m,
                      staticCfg: { ...m.staticCfg, color: e.target.value },
                    }))
                  }
                />
              </div>
              <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
                {SWATCHES.map((hex) => (
                  <button
                    key={hex}
                    onClick={() =>
                      patchMode((m) => ({ ...m, staticCfg: { ...m.staticCfg, color: hex } }))
                    }
                    style={{
                      width: 26,
                      height: 26,
                      borderRadius: '50%',
                      background: hex,
                      border:
                        modeCfg.staticCfg.color.toUpperCase() === hex
                          ? '2px solid #fff'
                          : '1px solid rgba(255,255,255,0.18)',
                      cursor: 'pointer',
                    }}
                  />
                ))}
              </div>
              <SliderRow
                label={t.brightness}
                value={modeCfg.staticCfg.brightness}
                onChange={(v) =>
                  patchMode((m) => ({ ...m, staticCfg: { ...m.staticCfg, brightness: v } }))
                }
              />
            </div>

            <div className="card" style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: 8, fontWeight: 600, fontSize: 13.5 }}>
                  <Clock size={15} color="#ff6a00" />
                  {t.timerTitle}
                </div>
                <button
                  className={`ra-switch ${modeCfg.staticCfg.timerEnabled ? 'on' : ''}`}
                  onClick={() =>
                    patchMode((m) => ({
                      ...m,
                      staticCfg: { ...m.staticCfg, timerEnabled: !m.staticCfg.timerEnabled },
                    }))
                  }
                >
                  <span className="ra-switch-thumb" />
                </button>
              </div>

              {modeCfg.staticCfg.timerEnabled && (
                <>
                  <div style={{ display: 'flex', gap: 6, background: 'var(--bg-elevated)', padding: 4, borderRadius: 10 }}>
                    {(['clock', 'interval'] as const).map((tm) => (
                      <button
                        key={tm}
                        onClick={() =>
                          patchMode((m) => ({
                            ...m,
                            staticCfg: { ...m.staticCfg, timerMode: tm },
                          }))
                        }
                        style={{
                          flex: 1,
                          padding: '6px 10px',
                          borderRadius: 7,
                          border: 'none',
                          background: modeCfg.staticCfg.timerMode === tm ? 'var(--bg-control)' : 'transparent',
                          color: modeCfg.staticCfg.timerMode === tm ? 'var(--text-primary)' : 'var(--text-secondary)',
                          fontSize: 12.5,
                          cursor: 'pointer',
                        }}
                      >
                        {tm === 'clock' ? t.timerModeClock : t.timerModeInterval}
                      </button>
                    ))}
                  </div>

                  {modeCfg.staticCfg.timerMode === 'interval' && (
                    <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: 8 }}>
                      {(
                        [
                          { key: 'intervalHours', label: t.hours },
                          { key: 'intervalMinutes', label: t.minutes },
                          { key: 'intervalSeconds', label: t.seconds },
                        ] as const
                      ).map((f) => (
                        <div key={f.key} style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
                          <span style={{ fontSize: 11.5, color: 'var(--text-muted)' }}>{f.label}</span>
                          <input
                            type="number"
                            min={0}
                            className="ra-input tabular"
                            value={modeCfg.staticCfg[f.key]}
                            onChange={(e) =>
                              patchMode((m) => ({
                                ...m,
                                staticCfg: {
                                  ...m.staticCfg,
                                  [f.key]: Math.max(0, Number(e.target.value)),
                                },
                              }))
                            }
                          />
                        </div>
                      ))}
                    </div>
                  )}

                  <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                    <span style={{ fontSize: 12.5, color: 'var(--text-secondary)' }}>{t.rotationsTitle}</span>
                    <button
                      className="btn-secondary"
                      style={{ padding: '5px 10px', fontSize: 12 }}
                      onClick={() =>
                        patchMode((m) => ({
                          ...m,
                          staticCfg: {
                            ...m.staticCfg,
                            rotations: [
                              ...m.staticCfg.rotations,
                              { id: `rot-${Date.now()}`, timeOfDay: '20:00', color: '#10B981' },
                            ],
                          },
                        }))
                      }
                    >
                      <Plus size={13} />
                      {t.addRotation}
                    </button>
                  </div>

                  <div style={{ display: 'flex', flexDirection: 'column', gap: 6, maxHeight: 120, overflowY: 'auto' }}>
                    {modeCfg.staticCfg.rotations.map((r) => (
                      <div key={r.id} style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                        {modeCfg.staticCfg.timerMode === 'clock' && (
                          <input
                            type="time"
                            className="ra-input tabular"
                            value={r.timeOfDay}
                            onChange={(e) =>
                              patchMode((m) => ({
                                ...m,
                                staticCfg: {
                                  ...m.staticCfg,
                                  rotations: m.staticCfg.rotations.map((x) =>
                                    x.id === r.id ? { ...x, timeOfDay: e.target.value } : x,
                                  ),
                                },
                              }))
                            }
                          />
                        )}
                        <input
                          type="color"
                          value={r.color}
                          onChange={(e) =>
                            patchMode((m) => ({
                              ...m,
                              staticCfg: {
                                ...m.staticCfg,
                                rotations: m.staticCfg.rotations.map((x) =>
                                  x.id === r.id ? { ...x, color: e.target.value.toUpperCase() } : x,
                                ),
                              },
                            }))
                          }
                          style={{ width: 34, height: 34, border: 'none', background: 'transparent', cursor: 'pointer' }}
                        />
                        <span className="mono" style={{ fontSize: 12, color: 'var(--text-secondary)', flex: 1 }}>
                          {r.color}
                        </span>
                        <button
                          className="btn-secondary"
                          style={{ padding: 6 }}
                          onClick={() =>
                            patchMode((m) => ({
                              ...m,
                              staticCfg: {
                                ...m.staticCfg,
                                rotations: m.staticCfg.rotations.filter((x) => x.id !== r.id),
                              },
                            }))
                          }
                        >
                          <Trash2 size={13} />
                        </button>
                      </div>
                    ))}
                  </div>
                  <div style={{ fontSize: 11.5, color: 'var(--text-muted)', lineHeight: 1.4 }}>
                    {t.clockRotationHint}
                  </div>
                </>
              )}
            </div>
          </div>
        )}

        {modeCfg.mode === 'animation' && (
          <div className="card" style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: 8 }}>
              {(
                [
                  { id: 'pulse', label: t.effectPulse, icon: Activity },
                  { id: 'gradient', label: t.effectGradient, icon: Palette },
                  { id: 'audio', label: t.effectAudio, icon: Volume2 },
                ] as const
              ).map((ef) => {
                const Icon = ef.icon;
                const active = modeCfg.animation.effect === ef.id;
                return (
                  <button
                    key={ef.id}
                    onClick={() =>
                      patchMode((m) => ({ ...m, animation: { ...m.animation, effect: ef.id } }))
                    }
                    style={{
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'center',
                      gap: 8,
                      padding: '10px 12px',
                      borderRadius: 10,
                      border: `1px solid ${active ? 'var(--accent)' : 'var(--border-subtle)'}`,
                      background: active ? 'var(--accent-soft)' : 'var(--bg-elevated)',
                      color: active ? 'var(--text-primary)' : 'var(--text-secondary)',
                      fontSize: 13,
                      fontWeight: 500,
                      cursor: 'pointer',
                    }}
                  >
                    <Icon size={15} />
                    {ef.label}
                  </button>
                );
              })}
            </div>

            {modeCfg.animation.effect === 'audio' && (
              <div style={{ fontSize: 12.5, color: 'var(--text-secondary)' }}>{t.audioHint}</div>
            )}

            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 16 }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
                <input
                  type="color"
                  value={modeCfg.animation.color}
                  onChange={(e) =>
                    patchMode((m) => ({
                      ...m,
                      animation: { ...m.animation, color: e.target.value.toUpperCase() },
                    }))
                  }
                  style={{ width: 38, height: 38, border: 'none', background: 'transparent', cursor: 'pointer' }}
                />
                <span style={{ fontSize: 13, color: 'var(--text-secondary)' }}>{t.primaryColor}</span>
              </div>
              <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
                <input
                  type="color"
                  value={modeCfg.animation.secondaryColor}
                  onChange={(e) =>
                    patchMode((m) => ({
                      ...m,
                      animation: { ...m.animation, secondaryColor: e.target.value.toUpperCase() },
                    }))
                  }
                  style={{ width: 38, height: 38, border: 'none', background: 'transparent', cursor: 'pointer' }}
                />
                <span style={{ fontSize: 13, color: 'var(--text-secondary)' }}>{t.secondaryColor}</span>
              </div>
            </div>

            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 16 }}>
              <SliderRow
                label={t.brightness}
                value={modeCfg.animation.brightness}
                onChange={(v) =>
                  patchMode((m) => ({ ...m, animation: { ...m.animation, brightness: v } }))
                }
              />
              {modeCfg.animation.effect === 'audio' ? (
                <SliderRow
                  label={t.sensitivity}
                  value={modeCfg.animation.sensitivity}
                  min={10}
                  max={100}
                  onChange={(v) =>
                    patchMode((m) => ({ ...m, animation: { ...m.animation, sensitivity: v } }))
                  }
                />
              ) : (
                <SliderRow
                  label={t.speed}
                  value={modeCfg.animation.speed}
                  min={1}
                  max={100}
                  onChange={(v) =>
                    patchMode((m) => ({ ...m, animation: { ...m.animation, speed: v } }))
                  }
                />
              )}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
