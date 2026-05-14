import React, { useRef, useEffect, useState, useCallback } from 'react';
import type { WorldView, MapMode, CountryView, RegionView } from '../types/world';

interface MapViewProps {
  world: WorldView;
  mapMode: MapMode;
  selectedCountry: CountryView | null;
  onSelectRegion: (region: RegionView | null) => void;
}

const COUNTRY_COLORS: Record<number, string> = {
  1: '#4fc3f7',
  2: '#e57373',
  3: '#81c784',
};

const MODE_COLORS: Record<MapMode, (value: number) => string> = {
  political: () => '#4fc3f7',
  economic: (v) => `hsl(${120 * v}, 70%, 50%)`,
  trade: (v) => `hsl(${30 + 30 * v}, 80%, 50%)`,
  logistics: (v) => `hsl(${280 + 40 * v}, 60%, 50%)`,
  military: (v) => `hsl(${0 + 10 * v}, 70%, ${40 + 20 * v}%)`,
  build: () => '#90a4ae',
  player: () => '#64ffda',
};

export function MapView({ world, mapMode, selectedCountry, onSelectRegion }: MapViewProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const [offset, setOffset] = useState({ x: 0, y: 0 });
  const [zoom, setZoom] = useState(1);
  const [dragging, setDragging] = useState(false);
  const [dragStart, setDragStart] = useState({ x: 0, y: 0 });
  const [hoveredRegion, setHoveredRegion] = useState<RegionView | null>(null);

  const allRegions = world.countries.flatMap(c =>
    c.regions.map(r => ({ ...r, countryId: c.id, countryName: c.name }))
  );

  const draw = useCallback(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const w = canvas.width;
    const h = canvas.height;

    // Background
    ctx.fillStyle = '#0d1b2a';
    ctx.fillRect(0, 0, w, h);

    // Grid
    ctx.strokeStyle = '#1b2838';
    ctx.lineWidth = 0.5;
    const gridSize = 50 * zoom;
    for (let x = (offset.x % gridSize); x < w; x += gridSize) {
      ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, h); ctx.stroke();
    }
    for (let y = (offset.y % gridSize); y < h; y += gridSize) {
      ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(w, y); ctx.stroke();
    }

    // Regions
    for (const region of allRegions) {
      const sx = region.x * zoom + offset.x;
      const sy = region.y * zoom + offset.y;
      const size = 60 * zoom * (0.5 + region.population / 500_000);

      const isSelected = selectedCountry && region.countryId === selectedCountry.id;
      const isHovered = hoveredRegion && region.id === hoveredRegion.id;

      let color: string;
      switch (mapMode) {
        case 'political':
          color = COUNTRY_COLORS[region.countryId] || '#888';
          break;
        case 'economic':
          color = MODE_COLORS.economic(region.infrastructure);
          break;
        case 'trade':
          color = MODE_COLORS.trade(region.urbanization);
          break;
        case 'military':
          color = MODE_COLORS.military(region.infrastructure);
          break;
        default:
          color = MODE_COLORS[mapMode](region.infrastructure);
      }

      // Region fill
      ctx.globalAlpha = isSelected || !selectedCountry ? 0.6 : 0.2;
      ctx.fillStyle = color;
      ctx.beginPath();
      ctx.arc(sx, sy, size, 0, Math.PI * 2);
      ctx.fill();

      // Border
      ctx.globalAlpha = isHovered ? 1 : 0.8;
      ctx.strokeStyle = isHovered ? '#fff' : color;
      ctx.lineWidth = isHovered ? 2 : 1;
      ctx.stroke();

      ctx.globalAlpha = 1;

      // Region name
      ctx.fillStyle = '#e6f1ff';
      ctx.font = `${11 * zoom}px sans-serif`;
      ctx.textAlign = 'center';
      ctx.fillText(region.name, sx, sy - size - 4);

      // Population
      ctx.fillStyle = '#8892b0';
      ctx.font = `${9 * zoom}px sans-serif`;
      ctx.fillText(`${(region.population / 1000).toFixed(0)}K`, sx, sy + 4);

      // Cities
      for (const city of region.cities) {
        const cx = city.x * zoom + offset.x;
        const cy = city.y * zoom + offset.y;

        ctx.fillStyle = city.is_capital ? '#ffd700' : city.is_port ? '#4fc3f7' : '#fff';
        ctx.beginPath();
        ctx.arc(cx, cy, (city.is_capital ? 5 : 3) * zoom, 0, Math.PI * 2);
        ctx.fill();

        ctx.fillStyle = '#e6f1ff';
        ctx.font = `${10 * zoom}px sans-serif`;
        ctx.fillText(city.name, cx, cy - 8 * zoom);
      }
    }

    // Trade routes (simplified lines between regions in trade mode)
    if (mapMode === 'trade' || mapMode === 'logistics') {
      ctx.strokeStyle = '#ffb74d40';
      ctx.lineWidth = 1;
      for (let i = 0; i < allRegions.length; i++) {
        for (let j = i + 1; j < allRegions.length; j++) {
          const a = allRegions[i];
          const b = allRegions[j];
          if (a.countryId !== b.countryId || Math.random() > 0.5) {
            ctx.beginPath();
            ctx.moveTo(a.x * zoom + offset.x, a.y * zoom + offset.y);
            ctx.lineTo(b.x * zoom + offset.x, b.y * zoom + offset.y);
            ctx.stroke();
          }
        }
      }
    }

    // Legend
    ctx.fillStyle = '#16213e';
    ctx.fillRect(w - 160, h - 80, 150, 70);
    ctx.strokeStyle = '#0f3460';
    ctx.strokeRect(w - 160, h - 80, 150, 70);
    ctx.fillStyle = '#8892b0';
    ctx.font = '11px sans-serif';
    ctx.textAlign = 'left';
    ctx.fillText(`Mode: ${mapMode}`, w - 150, h - 62);
    ctx.fillText(`Zoom: ${zoom.toFixed(1)}x`, w - 150, h - 48);
    ctx.fillText(`Regions: ${allRegions.length}`, w - 150, h - 34);
    ctx.fillText(`Countries: ${world.countries.length}`, w - 150, h - 20);
  }, [world, mapMode, selectedCountry, hoveredRegion, offset, zoom, allRegions]);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const observer = new ResizeObserver(() => {
      canvas.width = canvas.clientWidth;
      canvas.height = canvas.clientHeight;
      draw();
    });
    observer.observe(canvas);
    return () => observer.disconnect();
  }, [draw]);

  useEffect(() => { draw(); }, [draw]);

  const handleWheel = (e: React.WheelEvent) => {
    e.preventDefault();
    const delta = e.deltaY > 0 ? 0.9 : 1.1;
    setZoom(z => Math.max(0.2, Math.min(5, z * delta)));
  };

  const handleMouseDown = (e: React.MouseEvent) => {
    setDragging(true);
    setDragStart({ x: e.clientX - offset.x, y: e.clientY - offset.y });
  };

  const handleMouseMove = (e: React.MouseEvent) => {
    if (dragging) {
      setOffset({ x: e.clientX - dragStart.x, y: e.clientY - dragStart.y });
    }

    const canvas = canvasRef.current;
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    const mx = e.clientX - rect.left;
    const my = e.clientY - rect.top;

    let found: RegionView | null = null;
    for (const region of allRegions) {
      const sx = region.x * zoom + offset.x;
      const sy = region.y * zoom + offset.y;
      const size = 60 * zoom * (0.5 + region.population / 500_000);
      const dist = Math.sqrt((mx - sx) ** 2 + (my - sy) ** 2);
      if (dist < size) {
        found = region;
        break;
      }
    }
    setHoveredRegion(found);
  };

  const handleMouseUp = () => setDragging(false);

  const handleClick = () => {
    if (hoveredRegion) {
      onSelectRegion(hoveredRegion);
    }
  };

  return (
    <div style={{ position: 'relative', overflow: 'hidden', background: '#0d1b2a' }}>
      <canvas
        ref={canvasRef}
        style={{ width: '100%', height: '100%', cursor: dragging ? 'grabbing' : 'grab' }}
        onWheel={handleWheel}
        onMouseDown={handleMouseDown}
        onMouseMove={handleMouseMove}
        onMouseUp={handleMouseUp}
        onMouseLeave={handleMouseUp}
        onClick={handleClick}
      />
      {hoveredRegion && (
        <div style={{
          position: 'absolute',
          bottom: 90,
          left: 10,
          background: '#16213eee',
          border: '1px solid #0f3460',
          borderRadius: '6px',
          padding: '8px 12px',
          fontSize: '12px',
        }}>
          <div style={{ fontWeight: 700, color: '#e6f1ff', marginBottom: 4 }}>
            {hoveredRegion.name}
          </div>
          <div style={{ color: '#8892b0' }}>
            Pop: {(hoveredRegion.population / 1000).toFixed(0)}K |
            Infra: {(hoveredRegion.infrastructure * 100).toFixed(0)}% |
            Urban: {(hoveredRegion.urbanization * 100).toFixed(0)}%
          </div>
          <div style={{ color: '#8892b0' }}>
            Companies: {hoveredRegion.companies.length} |
            Cities: {hoveredRegion.cities.length}
          </div>
        </div>
      )}
    </div>
  );
}
