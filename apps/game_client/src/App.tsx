import React, { useState } from 'react';
import { useSimulation } from './hooks/useSimulation';
import { TopBar } from './components/TopBar';
import { MapView } from './components/MapView';
import { LeftSidebar } from './components/LeftSidebar';
import { RightPanel } from './components/RightPanel';
import { BottomPanel } from './components/BottomPanel';
import type { MapMode, CountryView, RegionView } from './types/world';

export function App() {
  const sim = useSimulation();
  const [mapMode, setMapMode] = useState<MapMode>('political');
  const [selectedCountry, setSelectedCountry] = useState<CountryView | null>(null);
  const [selectedRegion, setSelectedRegion] = useState<RegionView | null>(null);

  return (
    <div style={{
      display: 'grid',
      gridTemplateRows: '48px 1fr 200px',
      gridTemplateColumns: '220px 1fr 320px',
      height: '100vh',
      gap: 0,
    }}>
      <div style={{ gridColumn: '1 / -1' }}>
        <TopBar
          world={sim.world}
          isRunning={sim.isRunning}
          speed={sim.speed}
          onStart={sim.start}
          onPause={sim.pause}
          onTick={sim.tick}
          onSpeedChange={sim.changeSpeed}
        />
      </div>
      <LeftSidebar
        mapMode={mapMode}
        onMapModeChange={setMapMode}
        countries={sim.world.countries}
        onSelectCountry={setSelectedCountry}
      />
      <MapView
        world={sim.world}
        mapMode={mapMode}
        selectedCountry={selectedCountry}
        onSelectRegion={setSelectedRegion}
      />
      <RightPanel
        selectedCountry={selectedCountry}
        selectedRegion={selectedRegion}
        player={sim.world.player}
        markets={sim.world.markets}
      />
      <div style={{ gridColumn: '1 / -1' }}>
        <BottomPanel
          world={sim.world}
        />
      </div>
    </div>
  );
}
