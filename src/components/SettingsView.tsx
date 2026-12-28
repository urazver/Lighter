import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { check, Update } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';
import { Download, RefreshCw } from 'lucide-react';
import { AppStateConfig } from '../types';
import { dict, Lang } from '../i18n';

interface SettingsViewProps {
  state: AppStateConfig;
  onUpdateState: (next: AppStateConfig) => void;
}

export function SettingsView({ state, onUpdateState }: SettingsViewProps) {
  const lang: Lang = state.settings.language;
  const t = dict[lang];

  const [updateStatus, setUpdateStatus] = useState<string | null>(null);
  const [checking, setChecking] = useState(false);
  const [pendingUpdate, setPendingUpdate] = useState<Update | null>(null);
  const [downloading, setDownloading] = useState(false);

  const handleCheckUpdates = async () => {
    setChecking(true);
    setUpdateStatus(null);
    try {
      const upd = await check();
      if (upd) {
        setPendingUpdate(upd);
        setUpdateStatus(`${t.updateAvailable}: v${upd.version}`);
      } else {
        setPendingUpdate(null);
        setUpdateStatus(t.upToDate);
      }
    } catch (e) {
      setUpdateStatus(`${t.updateError}: ${String(e)}`);
    } finally {
      setChecking(false);
    }
  };

  const handleInstallUpdate = async () => {
    if (!pendingUpdate) return;
    setDownloading(true);
    try {
      await pendingUpdate.downloadAndInstall();
      await relaunch();
    } catch (e) {
      setUpdateStatus(`${t.updateError}: ${String(e)}`);
      setDownloading(false);
    }
  };

  const toggleAutostart = async () => {
    const next = !state.settings.autostart;
    try {
      await invoke('set_autostart', { enabled: next });
      onUpdateState({
        ...state,
        settings: { ...state.settings, autostart: next },
      });
    } catch (e) {
      console.error(e);
    }
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 16, height: '100%', overflowY: 'auto' }}>
      <div>
        <h2 style={{ margin: '0 0 4px', fontSize: 18, fontWeight: 600 }}>{t.settingsTitle}</h2>
        <div style={{ fontSize: 13, color: 'var(--text-secondary)' }}>{t.settingsDesc}</div>
      </div>

      {/* Language */}
      <div className="card" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
        <div style={{ fontWeight: 500 }}>{t.languageLabel}</div>
        <div style={{ display: 'flex', gap: 6, background: 'var(--bg-elevated)', padding: 4, borderRadius: 10 }}>
          {(['ru', 'en'] as Lang[]).map((l) => (
            <button
              key={l}
              onClick={() =>
                onUpdateState({ ...state, settings: { ...state.settings, language: l } })
              }
              style={{
                padding: '6px 14px',
                borderRadius: 7,
                border: 'none',
                background: lang === l ? 'var(--bg-control)' : 'transparent',
                color: lang === l ? 'var(--text-primary)' : 'var(--text-secondary)',
                fontWeight: 500,
                fontSize: 12.5,
                cursor: 'pointer',
              }}
            >
              {l === 'ru' ? 'Русский' : 'English'}
            </button>
          ))}
        </div>
      </div>

      {/* Autostart */}
      <div className="card" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 16 }}>
        <div>
          <div style={{ fontWeight: 500, marginBottom: 3 }}>{t.autostartTitle}</div>
          <div style={{ fontSize: 12.5, color: 'var(--text-muted)' }}>{t.autostartDesc}</div>
        </div>
        <button
          className={`ra-switch ${state.settings.autostart ? 'on' : ''}`}
          onClick={toggleAutostart}
        >
          <span className="ra-switch-thumb" />
        </button>
      </div>

      {/* Minimize to tray */}
      <div className="card" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 16 }}>
        <div>
          <div style={{ fontWeight: 500, marginBottom: 3 }}>{t.trayTitle}</div>
          <div style={{ fontSize: 12.5, color: 'var(--text-muted)' }}>{t.trayDesc}</div>
        </div>
        <button
          className={`ra-switch ${state.settings.minimizeToTray ? 'on' : ''}`}
          onClick={() =>
            onUpdateState({
              ...state,
              settings: { ...state.settings, minimizeToTray: !state.settings.minimizeToTray },
            })
          }
        >
          <span className="ra-switch-thumb" />
        </button>
      </div>

      {/* Turn off on sleep */}
      <div className="card" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 16 }}>
        <div>
          <div style={{ fontWeight: 500, marginBottom: 3 }}>{t.sleepTitle}</div>
          <div style={{ fontSize: 12.5, color: 'var(--text-muted)' }}>{t.sleepDesc}</div>
        </div>
        <button
          className={`ra-switch ${state.settings.turnOffOnSleep ? 'on' : ''}`}
          onClick={() =>
            onUpdateState({
              ...state,
              settings: { ...state.settings, turnOffOnSleep: !state.settings.turnOffOnSleep },
            })
          }
        >
          <span className="ra-switch-thumb" />
        </button>
      </div>

      {/* Updates (GitHub Releases) */}
      <div className="card" style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 16 }}>
          <div>
            <div style={{ fontWeight: 500, marginBottom: 3 }}>{t.updatesTitle}</div>
            <div style={{ fontSize: 12.5, color: 'var(--text-muted)' }}>
              {t.updatesDesc} <span className="mono">(v0.1.3)</span>
            </div>
          </div>
          {pendingUpdate ? (
            <button className="btn-primary" disabled={downloading} onClick={handleInstallUpdate}>
              <Download size={14} />
              {downloading ? t.downloadingUpdate : t.installUpdate}
            </button>
          ) : (
            <button className="btn-secondary" disabled={checking} onClick={handleCheckUpdates}>
              <RefreshCw size={14} />
              {checking ? t.checkingUpdates : t.checkUpdates}
            </button>
          )}
        </div>
        {updateStatus && (
          <div style={{ fontSize: 12.5, color: pendingUpdate ? 'var(--accent)' : 'var(--text-secondary)' }}>
            {updateStatus}
          </div>
        )}
      </div>
    </div>
  );
}
