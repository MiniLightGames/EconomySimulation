import React from 'react';
import type { MapMode, CountryView } from '../types/world';

interface LeftSidebarProps {
  mapMode: MapMode;
  onMapModeChange: (mode: MapMode) => void;
  countries: CountryView[];
  onSelectCountry: (country: CountryView | null) => void;
}

const MAP_MODES: { key: MapMode; label: string; color: string }[] = [
  { key: 'political', label: 'Political', color: '#4fc3f7' },
  { key: 'economic', label: 'Economic', color: '#81c784' },
  { key: 'trade', label: 'Trade', color: '#ffb74d' },
  { key: 'logistics', label: 'Logistics', color: '#ba68c8' },
  { key: 'military', label: 'Military', color: '#e57373' },
  { key: 'build', label: 'Build', color: '#90a4ae' },
  { key: 'player', label: 'Player', color: '#64ffda' },
];

const styles = {
  container: {
    background: '#16213e',
    borderRight: '1px solid #0f3460',
    padding: '12px',
    overflowY: 'auto' as const,
    display: 'flex',
    flexDirection: 'column' as const,
    gap: '12px',
  },
  sectionTitle: {
    fontSize: '11px',
    fontWeight: 700,
    textTransform: 'uppercase' as const,
    color: '#8892b0',
    letterSpacing: '1px',
    marginBottom: '6px',
  },
  modeBtn: (active: boolean, color: string) => ({
    display: 'flex',
    alignItems: 'center',
    gap: '8px',
    padding: '6px 10px',
    border: active ? `1px solid ${color}` : '1px solid transparent',
    borderRadius: '4px',
    background: active ? `${color}20` : 'transparent',
    color: active ? color : '#8892b0',
    cursor: 'pointer' as const,
    fontSize: '13px',
    width: '100%',
    textAlign: 'left' as const,
  }),
  countryBtn: (selected: boolean) => ({
    display: 'block',
    width: '100%',
    textAlign: 'left' as const,
    padding: '8px 10px',
    border: selected ? '1px solid #4fc3f7' : '1px solid #0f3460',
    borderRadius: '4px',
    background: selected ? '#0f346040' : 'transparent',
    color: '#e6f1ff',
    cursor: 'pointer' as const,
    fontSize: '13px',
    marginBottom: '4px',
  }),
  stat: {
    fontSize: '11px',
    color: '#8892b0',
    marginTop: '2px',
  },
};

export function LeftSidebar({ mapMode, onMapModeChange, countries, onSelectCountry }: LeftSidebarProps) {
  const [selectedId, setSelectedId] = React.useState<number | null>(null);

  return (
    <div style={styles.container}>
      <div>
        <div style={styles.sectionTitle}>Map Mode</div>
        {MAP_MODES.map(mode => (
          <button
            key={mode.key}
            style={styles.modeBtn(mapMode === mode.key, mode.color)}
            onClick={() => onMapModeChange(mode.key)}
          >
            <span style={{
              width: 8, height: 8, borderRadius: '50%',
              background: mode.color, display: 'inline-block',
            }} />
            {mode.label}
          </button>
        ))}
      </div>

      <div>
        <div style={styles.sectionTitle}>Countries</div>
        <button
          style={styles.countryBtn(selectedId === null)}
          onClick={() => { setSelectedId(null); onSelectCountry(null); }}
        >
          All Countries
        </button>
        {countries.map(c => (
          <button
            key={c.id}
            style={styles.countryBtn(selectedId === c.id)}
            onClick={() => { setSelectedId(c.id); onSelectCountry(c); }}
          >
            <div style={{ fontWeight: 600 }}>{c.name}</div>
            <div style={styles.stat}>
              Pop: {(c.population / 1000).toFixed(0)}K | GDP: {(c.gdp / 1_000_000).toFixed(2)}M
            </div>
            <div style={styles.stat}>
              {c.government_type} | Stability: {(c.stability * 100).toFixed(0)}%
            </div>
          </button>
        ))}
      </div>
    </div>
  );
}
