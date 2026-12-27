import { useState } from 'react';
import { Check, Edit3, Plus, Trash2 } from 'lucide-react';
import { AppStateConfig, Profile } from '../types';
import { dict, Lang } from '../i18n';

interface ProfilesViewProps {
  state: AppStateConfig;
  onUpdateState: (next: AppStateConfig) => void;
}

export function ProfilesView({ state, onUpdateState }: ProfilesViewProps) {
  const lang: Lang = state.settings.language;
  const t = dict[lang];
  const [name, setName] = useState('');
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editName, setEditName] = useState('');

  const createProfile = () => {
    if (!name.trim()) return;
    const prof: Profile = {
      id: `prof-${Date.now()}`,
      name: name.trim(),
      controlAll: state.controlAll,
      globalMode: structuredClone(state.globalMode),
      devices: structuredClone(state.devices),
    };
    onUpdateState({
      ...state,
      activeProfileId: prof.id,
      profiles: [...state.profiles, prof],
    });
    setName('');
  };

  const applyProfile = (prof: Profile) => {
    onUpdateState({
      ...state,
      controlAll: prof.controlAll,
      globalMode: structuredClone(prof.globalMode),
      devices: structuredClone(prof.devices),
      activeProfileId: prof.id,
    });
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 16, height: '100%', overflowY: 'auto' }}>
      <div>
        <h2 style={{ margin: '0 0 4px', fontSize: 18, fontWeight: 600 }}>{t.profilesTitle}</h2>
        <div style={{ fontSize: 13, color: 'var(--text-secondary)' }}>{t.profilesDesc}</div>
      </div>

      <div className="card" style={{ display: 'flex', gap: 10 }}>
        <input
          className="ra-input"
          style={{ flex: 1 }}
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder={t.newProfilePlaceholder}
          onKeyDown={(e) => {
            if (e.key === 'Enter') createProfile();
          }}
        />
        <button className="btn-primary" disabled={!name.trim()} onClick={createProfile}>
          <Plus size={15} />
          {t.createProfile}
        </button>
      </div>

      <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
        {state.profiles.map((p) => {
          const isActive = state.activeProfileId === p.id;
          const isEditing = editingId === p.id;
          return (
            <div
              key={p.id}
              className="card"
              style={{
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'space-between',
                gap: 12,
                padding: '14px 18px',
                borderColor: isActive ? 'var(--accent)' : 'var(--border-subtle)',
              }}
            >
              {isEditing ? (
                <div style={{ display: 'flex', gap: 8, flex: 1 }}>
                  <input
                    className="ra-input"
                    style={{ flex: 1 }}
                    value={editName}
                    onChange={(e) => setEditName(e.target.value)}
                    autoFocus
                  />
                  <button
                    className="btn-primary"
                    onClick={() => {
                      if (editName.trim()) {
                        onUpdateState({
                          ...state,
                          profiles: state.profiles.map((x) =>
                            x.id === p.id ? { ...x, name: editName.trim() } : x,
                          ),
                        });
                      }
                      setEditingId(null);
                    }}
                  >
                    <Check size={14} />
                  </button>
                </div>
              ) : (
                <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
                  <span style={{ fontWeight: 600, fontSize: 14 }}>{p.name}</span>
                  {isActive && (
                    <span
                      style={{
                        fontSize: 11,
                        color: 'var(--accent)',
                        background: 'var(--accent-soft)',
                        padding: '2px 8px',
                        borderRadius: 99,
                        fontWeight: 500,
                      }}
                    >
                      {t.activeProfile}
                    </span>
                  )}
                </div>
              )}

              <div style={{ display: 'flex', gap: 8 }}>
                <button className="btn-secondary" style={{ padding: '7px 12px' }} onClick={() => applyProfile(p)}>
                  {t.applyProfile}
                </button>
                <button
                  className="btn-secondary"
                  style={{ padding: '7px 10px' }}
                  onClick={() => {
                    setEditingId(p.id);
                    setEditName(p.name);
                  }}
                  title={t.rename}
                >
                  <Edit3 size={14} />
                </button>
                <button
                  className="btn-secondary"
                  style={{ padding: '7px 10px', color: 'var(--danger)' }}
                  onClick={() =>
                    onUpdateState({
                      ...state,
                      activeProfileId: state.activeProfileId === p.id ? null : state.activeProfileId,
                      profiles: state.profiles.filter((x) => x.id !== p.id),
                    })
                  }
                  title={t.delete}
                >
                  <Trash2 size={14} />
                </button>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
