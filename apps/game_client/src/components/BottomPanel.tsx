import React, { useState } from 'react';
import type { WorldView } from '../types/world';

interface BottomPanelProps {
  world: WorldView;
}

type Tab = 'timeline' | 'events' | 'charts' | 'markets';

const styles = {
  container: {
    background: '#16213e',
    borderTop: '1px solid #0f3460',
    display: 'flex',
    flexDirection: 'column' as const,
    height: '200px',
  },
  tabs: {
    display: 'flex',
    borderBottom: '1px solid #0f3460',
    padding: '0 8px',
  },
  tab: (active: boolean) => ({
    padding: '6px 16px',
    border: 'none',
    borderBottom: active ? '2px solid #4fc3f7' : '2px solid transparent',
    background: 'transparent',
    color: active ? '#e6f1ff' : '#8892b0',
    cursor: 'pointer' as const,
    fontSize: '12px',
    fontWeight: active ? 700 : 400,
  }),
  content: {
    flex: 1,
    overflowY: 'auto' as const,
    padding: '8px 12px',
    fontSize: '12px',
  },
};

function MiniChart({ data, color, label }: { data: number[]; color: string; label: string }) {
  if (data.length < 2) return null;

  const min = Math.min(...data);
  const max = Math.max(...data);
  const range = max - min || 1;
  const h = 60;
  const w = 200;

  const points = data
    .map((v, i) => {
      const x = (i / (data.length - 1)) * w;
      const y = h - ((v - min) / range) * h;
      return `${x},${y}`;
    })
    .join(' ');

  return (
    <div style={{ display: 'inline-block', marginRight: '20px' }}>
      <div style={{ color: '#8892b0', marginBottom: '4px', fontSize: '11px' }}>{label}</div>
      <svg width={w} height={h} style={{ background: '#0d1b2a', borderRadius: '4px' }}>
        <polyline
          points={points}
          fill="none"
          stroke={color}
          strokeWidth="1.5"
        />
      </svg>
      <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: '10px', color: '#8892b0' }}>
        <span>{min.toFixed(1)}</span>
        <span>{data[data.length - 1].toFixed(1)}</span>
        <span>{max.toFixed(1)}</span>
      </div>
    </div>
  );
}

export function BottomPanel({ world }: BottomPanelProps) {
  const [tab, setTab] = useState<Tab>('timeline');

  return (
    <div style={styles.container}>
      <div style={styles.tabs}>
        {(['timeline', 'events', 'charts', 'markets'] as Tab[]).map(t => (
          <button key={t} style={styles.tab(tab === t)} onClick={() => setTab(t)}>
            {t.charAt(0).toUpperCase() + t.slice(1)}
          </button>
        ))}
      </div>
      <div style={styles.content}>
        {tab === 'timeline' && (
          <div style={{ display: 'flex', gap: '20px' }}>
            {world.countries.map(c => (
              <div key={c.id} style={{
                flex: 1,
                background: '#0d1b2a',
                borderRadius: '6px',
                padding: '8px',
              }}>
                <div style={{ fontWeight: 700, color: '#e6f1ff', marginBottom: '4px' }}>
                  {c.name}
                </div>
                <div style={{ color: '#8892b0' }}>
                  GDP: {(c.gdp / 1_000_000).toFixed(2)}M |
                  Unemp: {(c.unemployment * 100).toFixed(1)}% |
                  Inflation: {(c.inflation * 100).toFixed(1)}%
                </div>
                <div style={{ color: '#8892b0' }}>
                  Stability: {(c.stability * 100).toFixed(0)}% |
                  Army: {c.army_size.toLocaleString()}
                </div>
              </div>
            ))}
          </div>
        )}

        {tab === 'events' && (
          <div>
            {world.events.length === 0 && (
              <div style={{ color: '#8892b0', fontStyle: 'italic' }}>No events yet...</div>
            )}
            {world.events.map((e, i) => (
              <div key={i} style={{
                padding: '4px 0',
                borderBottom: '1px solid #0f346030',
                display: 'flex',
                gap: '12px',
              }}>
                <span style={{ color: '#4fc3f7', minWidth: '60px' }}>Tick {e.tick}</span>
                <span style={{ color: '#c792ea', minWidth: '120px' }}>{e.event_type}</span>
                <span style={{ color: '#e6f1ff' }}>{e.description}</span>
              </div>
            ))}
          </div>
        )}

        {tab === 'charts' && (
          <div style={{ display: 'flex', flexWrap: 'wrap', gap: '12px' }}>
            <MiniChart data={world.analytics.gdp_history} color="#81c784" label="GDP" />
            <MiniChart data={world.analytics.inflation_history} color="#e57373" label="Inflation" />
            <MiniChart data={world.analytics.unemployment_history} color="#ffb74d" label="Unemployment" />
            <MiniChart data={world.analytics.trade_history} color="#4fc3f7" label="Trade Volume" />
            <MiniChart data={world.analytics.stability_history} color="#ba68c8" label="Stability" />
          </div>
        )}

        {tab === 'markets' && (
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(250px, 1fr))', gap: '8px' }}>
            {world.markets.slice(0, 12).map((m, i) => (
              <div key={i} style={{
                background: '#0d1b2a',
                borderRadius: '4px',
                padding: '6px 10px',
                display: 'flex',
                justifyContent: 'space-between',
                alignItems: 'center',
              }}>
                <span style={{ color: '#e6f1ff', fontWeight: 600 }}>{m.product_name}</span>
                <div>
                  <span style={{ color: '#e6f1ff' }}>{m.price.toFixed(1)}</span>
                  {m.shortage > 0 && (
                    <span style={{ color: '#ff6b6b', marginLeft: '8px', fontSize: '10px' }}>
                      SHORTAGE
                    </span>
                  )}
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
