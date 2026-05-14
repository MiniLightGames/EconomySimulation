import { useState, useCallback, useRef, useEffect } from 'react';
import type { WorldView } from '../types/world';

// Mock simulation engine for development before WASM is loaded
function createMockWorld(tick: number): WorldView {
  const baseGdp = 1_000_000;
  const growth = Math.sin(tick * 0.05) * 0.02;

  return {
    tick,
    countries: [
      {
        id: 1,
        name: 'Northland',
        gdp: baseGdp * (1 + growth),
        population: 550_000 + tick * 10,
        unemployment: 0.05 + Math.sin(tick * 0.1) * 0.02,
        inflation: 0.03 + Math.cos(tick * 0.08) * 0.01,
        stability: 0.7 + Math.sin(tick * 0.03) * 0.05,
        legitimacy: 0.75,
        budget_balance: 5_000 + Math.sin(tick * 0.1) * 2000,
        debt: 200_000,
        army_size: 10_000,
        government_type: 'Democracy',
        regions: [
          {
            id: 1, name: 'Northern Plains', x: 100, y: 200, population: 300_000,
            infrastructure: 0.6, urbanization: 0.4,
            companies: [
              { name: 'Farm (Northern Plains)', company_type: 'SmallBusiness', cash: 20000, profit: 500, employees: 20, lifecycle: 'Active' },
              { name: 'Bakery (Northern Plains)', company_type: 'SmallBusiness', cash: 15000, profit: 300, employees: 10, lifecycle: 'Active' },
            ],
            cities: [
              { id: 1, name: 'Nordheim', x: 120, y: 210, population: 250_000, is_capital: true, is_port: false },
            ],
          },
          {
            id: 2, name: 'Northern Coast', x: 50, y: 150, population: 200_000,
            infrastructure: 0.5, urbanization: 0.3,
            companies: [
              { name: 'Farm (Northern Coast)', company_type: 'SmallBusiness', cash: 18000, profit: 400, employees: 15, lifecycle: 'Active' },
            ],
            cities: [
              { id: 2, name: 'Port Norra', x: 60, y: 140, population: 150_000, is_capital: false, is_port: true },
            ],
          },
        ],
        parties: [
          { name: 'Progressive Party', ideology: 0.7, support: 0.35 },
          { name: 'Conservative Party', ideology: 0.3, support: 0.4 },
        ],
      },
      {
        id: 2,
        name: 'Southland',
        gdp: 800_000 * (1 + growth * 0.8),
        population: 400_000 + tick * 8,
        unemployment: 0.08 + Math.sin(tick * 0.1) * 0.03,
        inflation: 0.05 + Math.cos(tick * 0.08) * 0.02,
        stability: 0.6 + Math.sin(tick * 0.04) * 0.08,
        legitimacy: 0.5,
        budget_balance: -2_000 + Math.sin(tick * 0.1) * 3000,
        debt: 350_000,
        army_size: 25_000,
        government_type: 'Authoritarian',
        regions: [
          {
            id: 3, name: 'Southern Desert', x: 200, y: 400, population: 250_000,
            infrastructure: 0.4, urbanization: 0.3,
            companies: [],
            cities: [
              { id: 3, name: 'Al-Sahra', x: 210, y: 410, population: 300_000, is_capital: true, is_port: false },
            ],
          },
        ],
        parties: [
          { name: 'Ruling Party', ideology: 0.3, support: 0.6 },
        ],
      },
      {
        id: 3,
        name: 'Eastland',
        gdp: 1_200_000 * (1 + growth * 1.2),
        population: 600_000 + tick * 12,
        unemployment: 0.04 + Math.sin(tick * 0.1) * 0.01,
        inflation: 0.02 + Math.cos(tick * 0.08) * 0.005,
        stability: 0.8 + Math.sin(tick * 0.02) * 0.03,
        legitimacy: 0.8,
        budget_balance: 15_000 + Math.sin(tick * 0.1) * 5000,
        debt: 150_000,
        army_size: 8_000,
        government_type: 'Democracy',
        regions: [
          {
            id: 5, name: 'Eastern Forest', x: 350, y: 200, population: 350_000,
            infrastructure: 0.7, urbanization: 0.5,
            companies: [],
            cities: [
              { id: 5, name: 'Waldstadt', x: 360, y: 190, population: 400_000, is_capital: true, is_port: false },
            ],
          },
        ],
        parties: [
          { name: 'Progressive Party', ideology: 0.7, support: 0.45 },
          { name: 'Conservative Party', ideology: 0.3, support: 0.35 },
        ],
      },
    ],
    markets: [
      { product_name: 'Wheat', product_id: 1, region_id: 1, price: 5 + Math.sin(tick * 0.1) * 0.5, price_change: Math.sin(tick * 0.1) * 0.02, supply: 500, demand: 400 + tick % 50, shortage: 0 },
      { product_name: 'Bread', product_id: 3, region_id: 1, price: 8 + Math.cos(tick * 0.08) * 0.8, price_change: Math.cos(tick * 0.08) * 0.01, supply: 300, demand: 350, shortage: 50 },
      { product_name: 'Steel', product_id: 4, region_id: 1, price: 50 + Math.sin(tick * 0.05) * 5, price_change: Math.sin(tick * 0.05) * 0.03, supply: 200, demand: 180, shortage: 0 },
      { product_name: 'Oil', product_id: 6, region_id: 1, price: 40 + Math.cos(tick * 0.06) * 4, price_change: Math.cos(tick * 0.06) * 0.02, supply: 150, demand: 200, shortage: 50 },
      { product_name: 'Iron Ore', product_id: 5, region_id: 1, price: 20 + Math.sin(tick * 0.07) * 2, price_change: Math.sin(tick * 0.07) * 0.01, supply: 400, demand: 350, shortage: 0 },
      { product_name: 'Medicine', product_id: 8, region_id: 1, price: 30 + Math.cos(tick * 0.04) * 3, price_change: Math.cos(tick * 0.04) * 0.02, supply: 100, demand: 120, shortage: 20 },
    ],
    events: tick > 10 ? [
      { tick: tick - 5, event_type: 'PriceSpike', description: 'Oil prices surged by 15%' },
      { tick: tick - 3, event_type: 'ElectionHeld', description: 'Elections in Northland: Progressive Party wins' },
      { tick: tick - 1, event_type: 'ContractSigned', description: 'New trade deal between Northland and Eastland' },
    ] : [],
    analytics: {
      gdp_history: Array.from({ length: Math.min(tick, 52) }, (_, i) => baseGdp * (1 + Math.sin(i * 0.05) * 0.02)),
      inflation_history: Array.from({ length: Math.min(tick, 52) }, (_, i) => 0.03 + Math.cos(i * 0.08) * 0.01),
      unemployment_history: Array.from({ length: Math.min(tick, 52) }, (_, i) => 0.05 + Math.sin(i * 0.1) * 0.02),
      trade_history: Array.from({ length: Math.min(tick, 52) }, (_, i) => 50000 + Math.sin(i * 0.1) * 5000),
      stability_history: Array.from({ length: Math.min(tick, 52) }, (_, i) => 0.7 + Math.sin(i * 0.03) * 0.05),
    },
    player: {
      name: 'Player 1',
      role: 'Entrepreneur',
      cash: 100_000 + tick * 50,
      total_assets: 100_000 + tick * 100,
      total_debt: 0,
      reputation: 0.5 + tick * 0.001,
      political_influence: 0.1 + tick * 0.0005,
      companies: [],
    },
  };
}

export function useSimulation() {
  const [world, setWorld] = useState<WorldView>(() => createMockWorld(0));
  const [isRunning, setIsRunning] = useState(false);
  const [speed, setSpeed] = useState(1);
  const tickRef = useRef(0);
  const intervalRef = useRef<ReturnType<typeof setInterval> | null>(null);

  const tick = useCallback(() => {
    tickRef.current += 1;
    setWorld(createMockWorld(tickRef.current));
  }, []);

  const start = useCallback(() => {
    setIsRunning(true);
  }, []);

  const pause = useCallback(() => {
    setIsRunning(false);
  }, []);

  const changeSpeed = useCallback((newSpeed: number) => {
    setSpeed(newSpeed);
  }, []);

  useEffect(() => {
    if (isRunning) {
      const ms = Math.max(50, 1000 / speed);
      intervalRef.current = setInterval(tick, ms);
    } else if (intervalRef.current) {
      clearInterval(intervalRef.current);
      intervalRef.current = null;
    }
    return () => {
      if (intervalRef.current) clearInterval(intervalRef.current);
    };
  }, [isRunning, speed, tick]);

  return { world, isRunning, speed, tick, start, pause, changeSpeed };
}
