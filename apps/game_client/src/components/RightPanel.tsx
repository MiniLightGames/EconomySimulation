import React from 'react';
import type { CountryView, RegionView, PlayerView, MarketView } from '../types/world';

interface RightPanelProps {
  selectedCountry: CountryView | null;
  selectedRegion: RegionView | null;
  player: PlayerView | null;
  markets: MarketView[];
}

const styles = {
  container: {
    background: '#16213e',
    borderLeft: '1px solid #0f3460',
    padding: '12px',
    overflowY: 'auto' as const,
    fontSize: '13px',
  },
  title: {
    fontSize: '14px',
    fontWeight: 700,
    color: '#e6f1ff',
    marginBottom: '8px',
    borderBottom: '1px solid #0f3460',
    paddingBottom: '4px',
  },
  section: {
    marginBottom: '16px',
  },
  label: {
    fontSize: '11px',
    color: '#8892b0',
    textTransform: 'uppercase' as const,
    marginBottom: '2px',
  },
  row: {
    display: 'flex',
    justifyContent: 'space-between',
    padding: '3px 0',
    borderBottom: '1px solid #0f346030',
  },
  value: {
    color: '#e6f1ff',
    fontWeight: 500,
  },
  positive: { color: '#64ffda' },
  negative: { color: '#ff6b6b' },
};

function formatPct(n: number): string {
  return `${(n * 100).toFixed(1)}%`;
}

function formatMoney(n: number): string {
  if (Math.abs(n) >= 1_000_000) return `${(n / 1_000_000).toFixed(2)}M`;
  if (Math.abs(n) >= 1_000) return `${(n / 1_000).toFixed(1)}K`;
  return n.toFixed(0);
}

function PriceIndicator({ change }: { change: number }) {
  if (Math.abs(change) < 0.001) return <span style={{ color: '#8892b0' }}>—</span>;
  const positive = change > 0;
  return (
    <span style={positive ? styles.positive : styles.negative}>
      {positive ? '▲' : '▼'} {formatPct(Math.abs(change))}
    </span>
  );
}

export function RightPanel({ selectedCountry, selectedRegion, player, markets }: RightPanelProps) {
  const uniqueMarkets = markets.reduce<MarketView[]>((acc, m) => {
    if (!acc.some(x => x.product_id === m.product_id)) acc.push(m);
    return acc;
  }, []);

  return (
    <div style={styles.container}>
      {selectedCountry ? (
        <div>
          <div style={styles.title}>{selectedCountry.name}</div>

          <div style={styles.section}>
            <div style={styles.label}>Economy</div>
            <div style={styles.row}>
              <span>GDP</span>
              <span style={styles.value}>{formatMoney(selectedCountry.gdp)}</span>
            </div>
            <div style={styles.row}>
              <span>Unemployment</span>
              <span style={styles.value}>{formatPct(selectedCountry.unemployment)}</span>
            </div>
            <div style={styles.row}>
              <span>Inflation</span>
              <span style={styles.value}>{formatPct(selectedCountry.inflation)}</span>
            </div>
            <div style={styles.row}>
              <span>Budget</span>
              <span style={selectedCountry.budget_balance >= 0 ? styles.positive : styles.negative}>
                {formatMoney(selectedCountry.budget_balance)}
              </span>
            </div>
            <div style={styles.row}>
              <span>Debt</span>
              <span style={styles.negative}>{formatMoney(selectedCountry.debt)}</span>
            </div>
          </div>

          <div style={styles.section}>
            <div style={styles.label}>Politics</div>
            <div style={styles.row}>
              <span>Stability</span>
              <span style={styles.value}>{formatPct(selectedCountry.stability)}</span>
            </div>
            <div style={styles.row}>
              <span>Legitimacy</span>
              <span style={styles.value}>{formatPct(selectedCountry.legitimacy)}</span>
            </div>
            <div style={styles.row}>
              <span>Government</span>
              <span style={styles.value}>{selectedCountry.government_type}</span>
            </div>
          </div>

          <div style={styles.section}>
            <div style={styles.label}>Military</div>
            <div style={styles.row}>
              <span>Army</span>
              <span style={styles.value}>{selectedCountry.army_size.toLocaleString()}</span>
            </div>
          </div>

          <div style={styles.section}>
            <div style={styles.label}>Parties</div>
            {selectedCountry.parties.map(p => (
              <div key={p.name} style={styles.row}>
                <span>{p.name}</span>
                <span style={styles.value}>{formatPct(p.support)}</span>
              </div>
            ))}
          </div>

          <div style={styles.section}>
            <div style={styles.label}>Regions ({selectedCountry.regions.length})</div>
            {selectedCountry.regions.map(r => (
              <div key={r.id} style={{
                padding: '4px 0',
                borderBottom: '1px solid #0f346030',
              }}>
                <div style={{ fontWeight: 600, color: '#e6f1ff' }}>{r.name}</div>
                <div style={{ fontSize: '11px', color: '#8892b0' }}>
                  Pop: {(r.population / 1000).toFixed(0)}K | Companies: {r.companies.length}
                </div>
              </div>
            ))}
          </div>
        </div>
      ) : selectedRegion ? (
        <div>
          <div style={styles.title}>{selectedRegion.name}</div>
          <div style={styles.row}>
            <span>Population</span>
            <span style={styles.value}>{(selectedRegion.population / 1000).toFixed(0)}K</span>
          </div>
          <div style={styles.row}>
            <span>Infrastructure</span>
            <span style={styles.value}>{formatPct(selectedRegion.infrastructure)}</span>
          </div>
          <div style={styles.row}>
            <span>Urbanization</span>
            <span style={styles.value}>{formatPct(selectedRegion.urbanization)}</span>
          </div>
          <div style={styles.section}>
            <div style={styles.label}>Companies ({selectedRegion.companies.length})</div>
            {selectedRegion.companies.map(c => (
              <div key={c.name} style={{ padding: '4px 0', borderBottom: '1px solid #0f346030' }}>
                <div style={{ fontWeight: 600, color: '#e6f1ff' }}>{c.name}</div>
                <div style={{ fontSize: '11px', color: '#8892b0' }}>
                  {c.company_type} | Employees: {c.employees} | Cash: {formatMoney(c.cash)}
                </div>
              </div>
            ))}
          </div>
        </div>
      ) : (
        <div>
          <div style={styles.title}>Markets</div>
          {uniqueMarkets.map(m => (
            <div key={`${m.product_id}-${m.region_id}`} style={styles.row}>
              <span>{m.product_name}</span>
              <span>
                <span style={styles.value}>{m.price.toFixed(1)}</span>{' '}
                <PriceIndicator change={m.price_change} />
              </span>
            </div>
          ))}

          {player && (
            <div style={{ marginTop: '16px' }}>
              <div style={styles.title}>Player</div>
              <div style={styles.row}>
                <span>Role</span>
                <span style={{ ...styles.value, color: '#c792ea' }}>{player.role}</span>
              </div>
              <div style={styles.row}>
                <span>Cash</span>
                <span style={styles.positive}>{formatMoney(player.cash)}</span>
              </div>
              <div style={styles.row}>
                <span>Reputation</span>
                <span style={styles.value}>{formatPct(player.reputation)}</span>
              </div>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
