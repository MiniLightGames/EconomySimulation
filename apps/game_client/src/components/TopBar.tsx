import React from 'react';
import type { WorldView } from '../types/world';

interface TopBarProps {
  world: WorldView;
  isRunning: boolean;
  speed: number;
  onStart: () => void;
  onPause: () => void;
  onTick: () => void;
  onSpeedChange: (speed: number) => void;
}

const styles = {
  container: {
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    height: '48px',
    background: '#16213e',
    borderBottom: '1px solid #0f3460',
    padding: '0 16px',
    gap: '16px',
  } as React.CSSProperties,
  section: {
    display: 'flex',
    alignItems: 'center',
    gap: '12px',
  } as React.CSSProperties,
  label: {
    fontSize: '12px',
    color: '#8892b0',
  } as React.CSSProperties,
  value: {
    fontSize: '14px',
    fontWeight: 600,
    color: '#e6f1ff',
  } as React.CSSProperties,
  btn: {
    padding: '4px 12px',
    border: '1px solid #0f3460',
    borderRadius: '4px',
    background: '#1a1a2e',
    color: '#e6f1ff',
    cursor: 'pointer',
    fontSize: '13px',
  } as React.CSSProperties,
  btnActive: {
    background: '#0f3460',
    borderColor: '#533483',
  } as React.CSSProperties,
};

function formatMoney(n: number): string {
  if (Math.abs(n) >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`;
  if (Math.abs(n) >= 1_000) return `${(n / 1_000).toFixed(1)}K`;
  return n.toFixed(0);
}

export function TopBar({ world, isRunning, speed, onStart, onPause, onTick, onSpeedChange }: TopBarProps) {
  const year = Math.floor(world.tick / 52);
  const week = world.tick % 52;

  return (
    <div style={styles.container}>
      <div style={styles.section}>
        <div>
          <span style={styles.label}>Year </span>
          <span style={styles.value}>{year}</span>
          <span style={styles.label}> Week </span>
          <span style={styles.value}>{week}</span>
        </div>
        <div>
          <span style={styles.label}>Tick </span>
          <span style={styles.value}>{world.tick}</span>
        </div>
      </div>

      <div style={styles.section}>
        <button style={styles.btn} onClick={isRunning ? onPause : onStart}>
          {isRunning ? '⏸ Pause' : '▶ Play'}
        </button>
        <button style={styles.btn} onClick={onTick} disabled={isRunning}>
          ⏭ Step
        </button>
        {[1, 2, 5, 10].map(s => (
          <button
            key={s}
            style={{ ...styles.btn, ...(speed === s ? styles.btnActive : {}) }}
            onClick={() => onSpeedChange(s)}
          >
            {s}x
          </button>
        ))}
      </div>

      {world.player && (
        <div style={styles.section}>
          <div>
            <span style={styles.label}>Cash </span>
            <span style={{ ...styles.value, color: '#64ffda' }}>{formatMoney(world.player.cash)}</span>
          </div>
          <div>
            <span style={styles.label}>Assets </span>
            <span style={styles.value}>{formatMoney(world.player.total_assets)}</span>
          </div>
          <div>
            <span style={styles.label}>Role </span>
            <span style={{ ...styles.value, color: '#c792ea' }}>{world.player.role}</span>
          </div>
        </div>
      )}
    </div>
  );
}
