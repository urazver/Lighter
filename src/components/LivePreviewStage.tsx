import { LedPoint, MonitorLayoutItem } from '../types';

interface LivePreviewStageProps {
  monitors: MonitorLayoutItem[];
  ledPoints: LedPoint[];
  colors: number[][];
  power: boolean;
}

export function LivePreviewStage({ monitors, ledPoints, colors, power }: LivePreviewStageProps) {
  const activeMonitors = monitors.filter((m) => m.enabled);

  return (
    <div
      style={{
        position: 'relative',
        width: '100%',
        height: 170,
        borderRadius: 14,
        background: 'radial-gradient(circle at 50% 50%, #151821 0%, #0b0c10 100%)',
        border: '1px solid var(--border-subtle)',
        overflow: 'hidden',
      }}
    >
      {/* Ambient soft glow from LEDs */}
      {power &&
        ledPoints.map((pt, i) => {
          const [r, g, b] = colors[i] || [0, 0, 0];
          if (r + g + b < 8) return null;
          return (
            <div
              key={`glow-${pt.index}`}
              style={{
                position: 'absolute',
                left: `${pt.x * 100}%`,
                top: `${pt.y * 100}%`,
                width: 44,
                height: 44,
                transform: 'translate(-50%, -50%)',
                borderRadius: '50%',
                background: `rgb(${r},${g},${b})`,
                opacity: 0.24,
                filter: 'blur(14px)',
                pointerEvents: 'none',
              }}
            />
          );
        })}

      {/* Monitor silhouettes */}
      {(activeMonitors.length > 0
        ? activeMonitors
        : [{ monitorId: 'default', name: 'Display', enabled: true, x: 0.14, y: 0.16, width: 0.72, height: 0.68 }]
      ).map((m) => (
        <div
          key={m.monitorId}
          style={{
            position: 'absolute',
            left: `${m.x * 100}%`,
            top: `${m.y * 100}%`,
            width: `${m.width * 100}%`,
            height: `${m.height * 100}%`,
            borderRadius: 8,
            background: '#101217',
            border: '1px solid rgba(255,255,255,0.12)',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            fontSize: 11,
            color: 'var(--text-muted)',
            boxShadow: '0 8px 24px rgba(0,0,0,0.6)',
          }}
        >
          {m.name}
        </div>
      ))}

      {/* Crisp LED dots */}
      {ledPoints.map((pt, i) => {
        const [r, g, b] = power ? colors[i] || [30, 32, 38] : [30, 32, 38];
        return (
          <div
            key={pt.index}
            style={{
              position: 'absolute',
              left: `${pt.x * 100}%`,
              top: `${pt.y * 100}%`,
              width: 6,
              height: 6,
              transform: 'translate(-50%, -50%)',
              borderRadius: '50%',
              background: `rgb(${r},${g},${b})`,
              boxShadow: power && r + g + b > 15 ? `0 0 8px rgb(${r},${g},${b})` : 'none',
            }}
          />
        );
      })}
    </div>
  );
}
