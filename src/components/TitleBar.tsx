import { getCurrentWindow } from '@tauri-apps/api/window';
import { Minus, Square, X } from 'lucide-react';

interface TitleBarProps {
  hasDevice: boolean;
  deviceCount: number;
  fps: number;
  language: 'ru' | 'en';
}

export function TitleBar({ hasDevice, deviceCount, fps, language }: TitleBarProps) {
  const win = getCurrentWindow();

  return (
    <header
      data-tauri-drag-region
      style={{
        height: 42,
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'space-between',
        padding: '0 14px 0 18px',
        background: 'var(--bg-root)',
        borderBottom: '1px solid var(--border-subtle)',
        flexShrink: 0,
      }}
    >
      <div data-tauri-drag-region style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
        {/* Clean Apple/Google-style glowing ring mark */}
        <div
          data-tauri-drag-region
          style={{
            width: 20,
            height: 20,
            borderRadius: 6,
            background: 'linear-gradient(135deg, #1e2028 0%, #121318 100%)',
            border: '1px solid rgba(255,255,255,0.1)',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            boxShadow: hasDevice ? '0 0 12px rgba(255, 106, 0, 0.35)' : 'none',
          }}
        >
          <div
            style={{
              width: 9,
              height: 9,
              borderRadius: '50%',
              border: '2px solid #ff6a00',
              boxShadow: '0 0 6px #ff6a00',
            }}
          />
        </div>
        <span
          data-tauri-drag-region
          style={{
            fontWeight: 600,
            fontSize: 13,
            letterSpacing: '0.06em',
            color: 'var(--text-primary)',
          }}
        >
          RAPID AOURUS
        </span>
        <span
          data-tauri-drag-region
          style={{
            fontSize: 11,
            color: hasDevice ? '#22c55e' : 'var(--text-muted)',
            background: hasDevice ? 'rgba(34, 197, 94, 0.1)' : 'rgba(255,255,255,0.04)',
            border: `1px solid ${hasDevice ? 'rgba(34, 197, 94, 0.25)' : 'var(--border-subtle)'}`,
            padding: '2px 8px',
            borderRadius: 99,
            display: 'inline-flex',
            alignItems: 'center',
            gap: 5,
          }}
        >
          <span
            style={{
              width: 6,
              height: 6,
              borderRadius: '50%',
              background: hasDevice ? '#22c55e' : '#646874',
            }}
          />
          {hasDevice
            ? language === 'ru'
              ? `Подключено (${deviceCount})`
              : `Connected (${deviceCount})`
            : language === 'ru'
              ? 'Нет устройства'
              : 'Offline'}
        </span>
        {hasDevice && fps > 0 && (
          <span
            data-tauri-drag-region
            className="mono tabular"
            style={{
              fontSize: 11,
              color: 'var(--accent)',
              background: 'var(--accent-soft)',
              border: '1px solid rgba(255, 106, 0, 0.25)',
              padding: '2px 8px',
              borderRadius: 99,
            }}
          >
            {fps} FPS
          </span>
        )}
      </div>

      <div style={{ display: 'flex', alignItems: 'center', gap: 4 }}>
        <button
          onClick={() => win.minimize()}
          style={{
            width: 30,
            height: 28,
            borderRadius: 7,
            border: 'none',
            background: 'transparent',
            color: 'var(--text-secondary)',
            cursor: 'pointer',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
          }}
          title="Minimize"
        >
          <Minus size={14} />
        </button>
        <button
          onClick={() => win.toggleMaximize()}
          style={{
            width: 30,
            height: 28,
            borderRadius: 7,
            border: 'none',
            background: 'transparent',
            color: 'var(--text-secondary)',
            cursor: 'pointer',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
          }}
          title="Maximize"
        >
          <Square size={12} />
        </button>
        <button
          onClick={() => win.close()}
          style={{
            width: 30,
            height: 28,
            borderRadius: 7,
            border: 'none',
            background: 'transparent',
            color: 'var(--text-secondary)',
            cursor: 'pointer',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
          }}
          title="Close"
        >
          <X size={14} />
        </button>
      </div>
    </header>
  );
}
