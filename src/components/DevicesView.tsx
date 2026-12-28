import { useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Plus, RefreshCw, Sparkles, Trash2 } from 'lucide-react';
import { AppStateConfig, DeviceConfig, DiscoveredDevice, LedPoint, SideCounts } from '../types';
import { dict, Lang } from '../i18n';
import { OpenRgbBanner } from './OpenRgbBanner';

interface DevicesViewProps {
  state: AppStateConfig;
  onUpdateState: (next: AppStateConfig) => void;
}

export function DevicesView({ state, onUpdateState }: DevicesViewProps) {
  const lang: Lang = state.settings.language;
  const t = dict[lang];

  const [activeId, setActiveId] = useState<string | null>(
    state.devices[0]?.id || null,
  );
  const [showScan, setShowScan] = useState(false);
  const [scanning, setScanning] = useState(false);
  const [found, setFound] = useState<DiscoveredDevice[]>([]);
  const [testingPath, setTestingPath] = useState<string | null>(null);
  const [openrgbRunning, setOpenrgbRunning] = useState(false);

  const canvasRef = useRef<HTMLDivElement | null>(null);
  const dragLedIdx = useRef<number | null>(null);

  const activeDev = state.devices.find((d) => d.id === activeId) || state.devices[0] || null;

  const patchDevice = (id: string, updater: (d: DeviceConfig) => DeviceConfig) => {
    onUpdateState({
      ...state,
      devices: state.devices.map((d) => (d.id === id ? updater(d) : d)),
    });
  };

  const runScan = async () => {
    setShowScan(true);
    setScanning(true);
    try {
      const [list, orgb] = await Promise.all([
        invoke<DiscoveredDevice[]>('scan_devices_cmd'),
        invoke<boolean>('check_openrgb_status_cmd'),
      ]);
      setOpenrgbRunning(orgb);
      setFound(list);
    } finally {
      setScanning(false);
    }
  };

  const handleTest = async (protocol: string, path: string) => {
    setTestingPath(path);
    try {
      await invoke('test_device_cmd', { protocol, path });
    } finally {
      setTestingPath(null);
    }
  };

  const applyDetailedLayout = async (
    dev: DeviceConfig,
    sides: SideCounts,
    preset: string,
    startCorner: NonNullable<DeviceConfig['startCorner']>,
    direction: NonNullable<DeviceConfig['direction']>,
  ) => {
    const pts = await invoke<LedPoint[]>('generate_led_layout_detailed_cmd', {
      sides,
      preset,
      startCorner,
      direction,
    });
    const total = sides.left + sides.top + sides.right + sides.bottom;
    patchDevice(dev.id, (d) => ({
      ...d,
      ledCount: total,
      layoutPreset: preset,
      startCorner,
      direction,
      sides,
      ledPoints: pts,
    }));
  };

  const applyTemplate = async (dev: DeviceConfig, count: number, preset: string) => {
    const sides = await invoke<SideCounts>('default_sides_cmd', { count, preset });
    await applyDetailedLayout(
      dev,
      sides,
      preset,
      dev.startCorner || 'bottom_left',
      dev.direction || 'cw',
    );
  };

  const handleCanvasPointerMove = (e: React.PointerEvent) => {
    if (dragLedIdx.current === null || !canvasRef.current || !activeDev) return;
    const rect = canvasRef.current.getBoundingClientRect();
    const nx = Math.max(0.03, Math.min(0.97, (e.clientX - rect.left) / rect.width));
    const ny = Math.max(0.04, Math.min(0.96, (e.clientY - rect.top) / rect.height));
    const idx = dragLedIdx.current;
    patchDevice(activeDev.id, (d) => ({
      ...d,
      layoutPreset: 'custom',
      ledPoints: d.ledPoints.map((p) => (p.index === idx ? { ...p, x: nx, y: ny } : p)),
    }));
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 16, height: '100%', overflowY: 'auto', paddingRight: 4 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 12 }}>
        <div>
          <h2 style={{ margin: '0 0 4px', fontSize: 18, fontWeight: 600 }}>{t.devicesTitle}</h2>
          <div style={{ fontSize: 13, color: 'var(--text-secondary)' }}>{t.devicesDesc}</div>
        </div>
        <button className="btn-primary" onClick={runScan}>
          <Plus size={15} />
          {t.addDevice}
        </button>
      </div>

      {showScan && (
        <div className="card" style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
            <span style={{ fontWeight: 600, fontSize: 13.5 }}>{t.findDeviceBtn}</span>
            <button className="btn-secondary" style={{ padding: '5px 10px', fontSize: 12 }} onClick={runScan}>
              <RefreshCw size={13} />
              {t.rescan}
            </button>
          </div>
          {scanning ? (
            <div style={{ fontSize: 13, color: 'var(--text-secondary)' }}>{t.scanning}</div>
          ) : (
            <>
              <OpenRgbBanner lang={lang} running={openrgbRunning} />
              {found.length === 0 ? (
                <div style={{ fontSize: 13, color: 'var(--text-muted)' }}>{t.noDevicesFound}</div>
              ) : (
                found.map((dev) => (
              <div
                key={dev.id}
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'space-between',
                  padding: '10px 12px',
                  borderRadius: 10,
                  background: 'var(--bg-elevated)',
                  border: '1px solid var(--border-subtle)',
                }}
              >
                <div>
                  <div style={{ fontWeight: 500, fontSize: 13 }}>{dev.name}</div>
                  <div className="mono" style={{ fontSize: 11.5, color: 'var(--text-muted)' }}>{dev.details}</div>
                </div>
                <div style={{ display: 'flex', gap: 8 }}>
                  <button
                    className="btn-secondary"
                    style={{ padding: '6px 10px', fontSize: 12 }}
                    disabled={testingPath !== null}
                    onClick={() => handleTest(dev.protocol, dev.path)}
                  >
                    <Sparkles size={13} />
                    {testingPath === dev.path ? t.testingBtn : t.testBtn}
                  </button>
                  <button
                    className="btn-primary"
                    style={{ padding: '6px 12px', fontSize: 12 }}
                    onClick={async () => {
                      const count = dev.ledCountHint || 60;
                      const preset = dev.protocol === 'openrgb_sdk' ? 'line_bottom' : 'monitor';
                      const pts = await invoke<LedPoint[]>('generate_led_layout_cmd', {
                        count,
                        preset,
                      });
                      const sides = await invoke<SideCounts>('default_sides_cmd', { count, preset });
                      const newDev: DeviceConfig = {
                        id: `dev-${Date.now()}`,
                        name: dev.name,
                        protocol: dev.protocol,
                        path: dev.path,
                        enabled: true,
                        ledCount: count,
                        layoutPreset: preset,
                        startCorner: 'bottom_left',
                        direction: 'cw',
                        sides,
                        ledPoints: pts,
                        modeConfig: state.globalMode,
                      };
                      onUpdateState({
                        ...state,
                        hasDevice: true,
                        selectedDeviceId: newDev.id,
                        devices: [...state.devices, newDev],
                      });
                      setActiveId(newDev.id);
                      setShowScan(false);
                    }}
                  >
                    {t.addDevice}
                  </button>
                </div>
              </div>
            ))
              )}
            </>
          )}
        </div>
      )}

      {/* Device Tabs */}
      {state.devices.length > 0 && (
        <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
          {state.devices.map((d) => {
            const isSel = activeDev?.id === d.id;
            return (
              <button
                key={d.id}
                onClick={() => setActiveId(d.id)}
                style={{
                  padding: '8px 14px',
                  borderRadius: 10,
                  border: `1px solid ${isSel ? 'var(--accent)' : 'var(--border-subtle)'}`,
                  background: isSel ? 'var(--accent-soft)' : 'var(--bg-surface)',
                  color: isSel ? 'var(--text-primary)' : 'var(--text-secondary)',
                  fontWeight: 500,
                  fontSize: 13,
                  cursor: 'pointer',
                }}
              >
                {d.name}
              </button>
            );
          })}
        </div>
      )}

      {activeDev && (
        <div className="card" style={{ display: 'flex', flexDirection: 'column', gap: 16 }}>
          <div style={{ display: 'grid', gridTemplateColumns: '1fr 140px auto auto', gap: 10, alignItems: 'end' }}>
            <div style={{ display: 'flex', flexDirection: 'column', gap: 5 }}>
              <span style={{ fontSize: 12, color: 'var(--text-muted)' }}>{t.renameDevice}</span>
              <input
                className="ra-input"
                value={activeDev.name}
                onChange={(e) =>
                  patchDevice(activeDev.id, (d) => ({ ...d, name: e.target.value }))
                }
              />
            </div>

            <div style={{ display: 'flex', flexDirection: 'column', gap: 5 }}>
              <span style={{ fontSize: 12, color: 'var(--text-muted)' }}>{t.ledCount}</span>
              <input
                type="number"
                min={1}
                max={250}
                className="ra-input tabular"
                value={activeDev.ledCount}
                onChange={(e) => {
                  const val = Math.max(1, Math.min(250, Number(e.target.value) || 1));
                  applyTemplate(activeDev, val, activeDev.layoutPreset === 'custom' ? 'monitor' : activeDev.layoutPreset);
                }}
              />
            </div>

            <button
              className="btn-secondary"
              disabled={testingPath !== null}
              onClick={() => handleTest(activeDev.protocol, activeDev.path)}
            >
              <Sparkles size={14} />
              {testingPath === activeDev.path ? t.testingBtn : t.testBtn}
            </button>

            <button
              className="btn-secondary"
              style={{ color: 'var(--danger)' }}
              onClick={() => {
                const rest = state.devices.filter((x) => x.id !== activeDev.id);
                onUpdateState({
                  ...state,
                  devices: rest,
                  hasDevice: rest.length > 0,
                  selectedDeviceId: rest[0]?.id || null,
                });
                setActiveId(rest[0]?.id || null);
              }}
            >
              <Trash2 size={14} />
              {t.removeDevice}
            </button>
          </div>

          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap', gap: 8 }}>
            <span style={{ fontSize: 12.5, color: 'var(--text-secondary)' }}>{t.layoutTemplate}:</span>
            <div style={{ display: 'flex', gap: 6 }}>
              {(
                [
                  { id: 'monitor', label: t.tplMonitor },
                  { id: 'u_shape', label: t.tplUShape },
                  { id: 'line_bottom', label: t.tplLine },
                ] as const
              ).map((tpl) => (
                <button
                  key={tpl.id}
                  className="btn-secondary"
                  style={{
                    padding: '6px 11px',
                    fontSize: 12,
                    borderColor: activeDev.layoutPreset === tpl.id ? 'var(--accent)' : undefined,
                  }}
                  onClick={() => applyTemplate(activeDev, activeDev.ledCount, tpl.id)}
                >
                  {tpl.label}
                </button>
              ))}
            </div>
          </div>

          {/* Start corner, direction, and exact LED counts per side */}
          {activeDev.layoutPreset !== 'line_bottom' && (
            <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 12 }}>
              <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
                <span style={{ fontSize: 12, color: 'var(--text-muted)' }}>{t.startCornerLabel}</span>
                <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 6 }}>
                  {(
                    [
                      { id: 'bottom_left', label: t.cornerBL },
                      { id: 'top_left', label: t.cornerTL },
                      { id: 'top_right', label: t.cornerTR },
                      { id: 'bottom_right', label: t.cornerBR },
                    ] as const
                  ).map((c) => {
                    const active = (activeDev.startCorner || 'bottom_left') === c.id;
                    return (
                      <button
                        key={c.id}
                        className="btn-secondary"
                        style={{
                          padding: '6px 8px',
                          fontSize: 12,
                          borderColor: active ? 'var(--accent)' : undefined,
                          background: active ? 'var(--accent-soft)' : undefined,
                        }}
                        onClick={() =>
                          applyDetailedLayout(
                            activeDev,
                            activeDev.sides || { left: 11, top: 20, right: 11, bottom: 18 },
                            activeDev.layoutPreset === 'custom' ? 'monitor' : activeDev.layoutPreset,
                            c.id,
                            activeDev.direction || 'cw',
                          )
                        }
                      >
                        {c.label}
                      </button>
                    );
                  })}
                </div>
              </div>

              <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
                <span style={{ fontSize: 12, color: 'var(--text-muted)' }}>{t.directionLabel}</span>
                <div style={{ display: 'flex', gap: 6 }}>
                  {(
                    [
                      { id: 'cw', label: t.dirCW },
                      { id: 'ccw', label: t.dirCCW },
                    ] as const
                  ).map((dir) => {
                    const active = (activeDev.direction || 'cw') === dir.id;
                    return (
                      <button
                        key={dir.id}
                        className="btn-secondary"
                        style={{
                          flex: 1,
                          padding: '8px 10px',
                          fontSize: 12,
                          borderColor: active ? 'var(--accent)' : undefined,
                          background: active ? 'var(--accent-soft)' : undefined,
                        }}
                        onClick={() =>
                          applyDetailedLayout(
                            activeDev,
                            activeDev.sides || { left: 11, top: 20, right: 11, bottom: 18 },
                            activeDev.layoutPreset === 'custom' ? 'monitor' : activeDev.layoutPreset,
                            activeDev.startCorner || 'bottom_left',
                            dir.id,
                          )
                        }
                      >
                        {dir.label}
                      </button>
                    );
                  })}
                </div>

                {/* Per-side LED counts */}
                <div style={{ display: 'grid', gridTemplateColumns: 'repeat(4, 1fr)', gap: 6, marginTop: 2 }}>
                  {(
                    [
                      { key: 'left', label: t.sideLeft },
                      { key: 'top', label: t.sideTop },
                      { key: 'right', label: t.sideRight },
                      { key: 'bottom', label: t.sideBottom },
                    ] as const
                  ).map((s) => {
                    const currentSides = activeDev.sides || {
                      left: 11,
                      top: 20,
                      right: 11,
                      bottom: 18,
                    };
                    return (
                      <div key={s.key} style={{ display: 'flex', flexDirection: 'column', gap: 3 }}>
                        <span style={{ fontSize: 11, color: 'var(--text-muted)' }}>{s.label}</span>
                        <input
                          type="number"
                          min={0}
                          max={120}
                          className="ra-input tabular"
                          style={{ padding: '5px 8px', fontSize: 12.5 }}
                          value={currentSides[s.key]}
                          onChange={(e) => {
                            const nextSides = {
                              ...currentSides,
                              [s.key]: Math.max(0, Math.min(120, Number(e.target.value) || 0)),
                            };
                            applyDetailedLayout(
                              activeDev,
                              nextSides,
                              activeDev.layoutPreset === 'custom' ? 'monitor' : activeDev.layoutPreset,
                              activeDev.startCorner || 'bottom_left',
                              activeDev.direction || 'cw',
                            );
                          }}
                        />
                      </div>
                    );
                  })}
                </div>
              </div>
            </div>
          )}

          {activeDev.layoutPreset === 'line_bottom' && (
            <div style={{ display: 'flex', gap: 8, alignItems: 'center' }}>
              <span style={{ fontSize: 12, color: 'var(--text-muted)' }}>{t.directionLabel}:</span>
              {(
                [
                  { id: 'cw', label: '→' },
                  { id: 'ccw', label: '←' },
                ] as const
              ).map((dir) => {
                const active = (activeDev.direction || 'cw') === dir.id;
                return (
                  <button
                    key={dir.id}
                    className="btn-secondary"
                    style={{
                      padding: '5px 14px',
                      fontSize: 12.5,
                      borderColor: active ? 'var(--accent)' : undefined,
                      background: active ? 'var(--accent-soft)' : undefined,
                    }}
                    onClick={() =>
                      applyDetailedLayout(
                        activeDev,
                        { left: 0, top: 0, right: 0, bottom: activeDev.ledCount },
                        'line_bottom',
                        'bottom_left',
                        dir.id,
                      )
                    }
                  >
                    {dir.label}
                  </button>
                );
              })}
            </div>
          )}

          <div style={{ fontSize: 12, color: 'var(--text-muted)' }}>{t.editorHint}</div>

          {/* Interactive LED Drag Canvas */}
          <div
            ref={canvasRef}
            onPointerMove={handleCanvasPointerMove}
            onPointerUp={() => {
              dragLedIdx.current = null;
            }}
            onPointerLeave={() => {
              dragLedIdx.current = null;
            }}
            style={{
              position: 'relative',
              height: 250,
              borderRadius: 14,
              background: 'var(--bg-root)',
              border: '1px solid var(--border-subtle)',
              overflow: 'hidden',
            }}
          >
            {/* Reference Monitor Outline */}
            <div
              style={{
                position: 'absolute',
                left: '14%',
                top: '18%',
                width: '72%',
                height: '64%',
                borderRadius: 10,
                border: '1px dashed rgba(255,255,255,0.12)',
                pointerEvents: 'none',
              }}
            />
            {activeDev.ledPoints.map((pt) => {
              const isFirst = pt.index === 0;
              return (
                <div
                  key={pt.index}
                  onPointerDown={(e) => {
                    e.stopPropagation();
                    dragLedIdx.current = pt.index;
                  }}
                  title={`LED #${pt.index + 1}`}
                  style={{
                    position: 'absolute',
                    left: `${pt.x * 100}%`,
                    top: `${pt.y * 100}%`,
                    width: isFirst ? 16 : 12,
                    height: isFirst ? 16 : 12,
                    transform: 'translate(-50%, -50%)',
                    borderRadius: '50%',
                    background: isFirst ? '#22c55e' : '#ff6a00',
                    border: '2px solid #ffffff',
                    boxShadow: isFirst
                      ? '0 0 12px rgba(34, 197, 94, 0.85)'
                      : '0 0 8px rgba(255, 106, 0, 0.55)',
                    cursor: 'grab',
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                    fontSize: 9,
                    fontWeight: 700,
                    color: '#000',
                    zIndex: isFirst ? 2 : 1,
                  }}
                >
                  {isFirst ? '1' : ''}
                </div>
              );
            })}
          </div>
        </div>
      )}
    </div>
  );
}
