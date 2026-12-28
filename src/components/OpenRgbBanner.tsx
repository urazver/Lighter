import { ExternalLink, Cpu } from 'lucide-react';
import { openUrl } from '@tauri-apps/plugin-opener';
import { dict, Lang } from '../i18n';

interface OpenRgbBannerProps {
  lang: Lang;
  running: boolean;
}

export function OpenRgbBanner({ lang, running }: OpenRgbBannerProps) {
  const t = dict[lang];

  return (
    <div
      style={{
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'space-between',
        gap: 12,
        padding: '10px 14px',
        borderRadius: 11,
        background: running ? 'rgba(34, 197, 94, 0.07)' : 'var(--bg-elevated)',
        border: `1px solid ${running ? 'rgba(34, 197, 94, 0.25)' : 'var(--border-subtle)'}`,
      }}
    >
      <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
        <div
          style={{
            width: 28,
            height: 28,
            borderRadius: 8,
            background: running ? 'rgba(34, 197, 94, 0.14)' : 'rgba(255,255,255,0.05)',
            color: running ? '#22c55e' : 'var(--text-secondary)',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            flexShrink: 0,
          }}
        >
          <Cpu size={15} />
        </div>
        <div>
          <div style={{ fontSize: 12.5, fontWeight: 500, color: running ? '#22c55e' : 'var(--text-primary)' }}>
            {running ? t.openrgbActive : t.openrgbOffline}
          </div>
          {!running && (
            <div style={{ fontSize: 11.5, color: 'var(--text-muted)' }}>{t.openrgbOfflineHint}</div>
          )}
        </div>
      </div>

      {!running && (
        <button
          className="btn-secondary"
          style={{ padding: '6px 10px', fontSize: 12, flexShrink: 0 }}
          onClick={() => openUrl('https://openrgb.org/')}
        >
          <ExternalLink size={12} />
          {t.openrgbDownload}
        </button>
      )}
    </div>
  );
}
