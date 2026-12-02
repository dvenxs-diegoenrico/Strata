import type { EntityId } from '@strata/sim';
import type { Game } from './game';
import { hash } from './names';
import type { Sprites } from './sprites';

const T = 24;
const WATER = [
  'water_coastal_origins_deep-a_base',
  'water_coastal_origins_shallow-a_base',
] as const;
const TOWN_COLORS = ['#e0b088', '#9ec1d9', '#b6d38a', '#d98fa5', '#f1cf72', '#b9a2e0'];

interface Person {
  readonly id: EntityId;
  readonly sex: number;
  readonly age: number;
  readonly lin: number;
}

interface Hit {
  readonly x: number;
  readonly y: number;
  readonly id: EntityId;
}

export interface ViewHandlers {
  onPerson(id: EntityId): void;
  onTown(index: number | undefined): void;
}

/** The map: hex-style (odd rows shifted) grid of 24px sprites, towns, walking people, a pannable camera. */
export class MapView {
  private readonly ctx: CanvasRenderingContext2D;
  private readonly cols: number;
  private readonly rows: number;
  private readonly land: HTMLCanvasElement;
  private readonly isLand: Uint8Array;
  private readonly tileOwner: Uint8Array;
  private readonly spots = new Map<number, { x: number; y: number }[]>();
  private cam = { x: 0, y: 0, zoom: 2 };
  private people = new Map<number, Person[]>();
  private hits: Hit[] = [];
  private drag: { x: number; y: number; cx: number; cy: number; moved: boolean } | undefined;
  private lastTownRefresh = -1;
  private towns: ReturnType<Game['towns']> = [];
  selectedTown: number | undefined;
  showTerritory = false;
  speedDays = 1;

  constructor(
    private readonly canvas: HTMLCanvasElement,
    private readonly game: Game,
    private readonly sprites: Sprites,
    private readonly handlers: ViewHandlers,
  ) {
    const ctx = canvas.getContext('2d');
    if (ctx === null) throw new Error('canvas 2d unavailable');
    this.ctx = ctx;
    const m = game.worldData.world.map;
    this.cols = m.width;
    this.rows = m.height;
    this.isLand = new Uint8Array(this.cols * this.rows);
    this.tileOwner = new Uint8Array(this.cols * this.rows);
    const grid = game.sim.world.grid(game.t.tiles).columns;
    for (let i = 0; i < this.isLand.length; i++) {
      this.isLand[i] = grid.biome[i] === 0 ? 0 : 1;
      this.tileOwner[i] = grid.town[i] ?? 0;
    }
    this.land = this.buildLand();
    this.towns = game.towns();
    this.computeSpots();
    this.centreOnTown(0);
    this.bind();
  }

  private px(i: number): { x: number; y: number } {
    const col = i % this.cols;
    const row = Math.floor(i / this.cols);
    return { x: col * T + (row & 1) * (T / 2), y: row * T };
  }

  // ---------------------------------------------------------------- static land layer

  private buildLand(): HTMLCanvasElement {
    const c = document.createElement('canvas');
    c.width = this.cols * T + T / 2;
    c.height = this.rows * T;
    const g = c.getContext('2d');
    if (g === null) throw new Error('canvas 2d unavailable');
    g.imageSmoothingEnabled = false;
    const grid = this.game.sim.world.grid(this.game.t.tiles).columns;
    const biomes = this.game.worldData.terrain.biomes;
    const s = this.sprites;
    const meadow = 'terrain_woodland_origins_meadow-a_base';
    for (let i = 0; i < this.isLand.length; i++) {
      if (this.isLand[i] === 0) continue;
      const { x, y } = this.px(i);
      const biome = biomes[(grid.biome[i] ?? 1) - 1]?.id ?? 'plains';
      const h = hash(i);
      const coastal = this.touchesSea(i);
      const draw = (id: string): void => s.draw(g, id, x, y);
      switch (biome) {
        case 'mountain':
          draw(
            h % 3 === 0
              ? 'terrain_highland_origins_mountain-b_base'
              : 'terrain_highland_origins_mountain-a_base',
          );
          break;
        case 'glacier':
          draw('terrain_highland_origins_mountain-b_base');
          g.fillStyle = 'rgba(240,248,255,0.55)';
          g.fillRect(x, y, T, T);
          break;
        case 'tundra':
          draw('terrain_highland_origins_scree-a_base');
          break;
        case 'desert':
          draw('terrain_coastal_origins_beach-a_base');
          break;
        case 'steppe':
          draw(coastal ? 'terrain_coastal_origins_beach-a_base' : meadow);
          break;
        case 'jungle':
          draw(meadow);
          draw('vegetation_woodland_origins_forest-b_base');
          break;
        case 'marsh':
          draw(meadow);
          draw('vegetation_riverine_origins_reeds-a_base');
          break;
        case 'forest':
          draw(meadow);
          draw(
            h % 2 === 0
              ? 'vegetation_woodland_origins_forest-a_base'
              : 'vegetation_woodland_origins_forest-b_base',
          );
          break;
        default:
          if ((grid.fertility[i] ?? 0) >= 120)
            draw(
              h % 2 === 0
                ? 'terrain_farmland_village_fertile-a_base'
                : 'terrain_farmland_village_fertile-b_base',
            );
          else draw(coastal ? 'terrain_coastal_origins_beach-a_base' : meadow);
          if (!coastal && h % 7 === 0) draw('vegetation_woodland_origins_shrub-a_base');
      }
    }
    return c;
  }

  private neighbours(i: number): number[] {
    const col = i % this.cols;
    const row = Math.floor(i / this.cols);
    const odd = row & 1;
    const d = odd
      ? [
          [1, 0],
          [1, -1],
          [0, -1],
          [-1, 0],
          [0, 1],
          [1, 1],
        ]
      : [
          [1, 0],
          [0, -1],
          [-1, -1],
          [-1, 0],
          [-1, 1],
          [0, 1],
        ];
    const out: number[] = [];
    for (const [dc, dr] of d) {
      const c = col + (dc ?? 0);
      const r = row + (dr ?? 0);
      if (c >= 0 && c < this.cols && r >= 0 && r < this.rows) out.push(r * this.cols + c);
    }
    return out;
  }

  private touchesSea(i: number): boolean {
    return this.neighbours(i).some((n) => this.isLand[n] === 0);
  }

  /** Candidate standing spots (tile centres) around each town centre, for houses and people. */
  private computeSpots(): void {
    for (const town of this.towns) {
      const c = this.px(town.tile);
      const list: { x: number; y: number; k: number }[] = [];
      for (let i = 0; i < this.isLand.length; i++) {
        if (this.isLand[i] === 0 || i === town.tile) continue;
        const p = this.px(i);
        const d = Math.hypot(p.x - c.x, p.y - c.y);
        if (d <= T * 2.3) list.push({ x: p.x, y: p.y, k: hash(i * 31 + town.index) });
      }
      list.sort((a, b) => a.k - b.k);
      this.spots.set(town.index, list);
    }
  }

  // ---------------------------------------------------------------- camera and input

  centreOnTown(index: number): void {
    const t = this.towns.find((x) => x.index === index) ?? this.towns[0];
    if (t === undefined) return;
    const p = this.px(t.tile);
    this.cam.x = p.x + T / 2 - this.canvas.clientWidth / (2 * this.cam.zoom);
    this.cam.y = p.y + T / 2 - this.canvas.clientHeight / (2 * this.cam.zoom);
    this.clamp();
  }

  zoomBy(factor: number): void {
    const z = Math.max(1, Math.min(4, this.cam.zoom * factor));
    const cx = this.cam.x + this.canvas.clientWidth / (2 * this.cam.zoom);
    const cy = this.cam.y + this.canvas.clientHeight / (2 * this.cam.zoom);
    this.cam.zoom = z;
    this.cam.x = cx - this.canvas.clientWidth / (2 * z);
    this.cam.y = cy - this.canvas.clientHeight / (2 * z);
    this.clamp();
  }

  pan(dx: number, dy: number): void {
    this.cam.x += dx / this.cam.zoom;
    this.cam.y += dy / this.cam.zoom;
    this.clamp();
  }

  private clamp(): void {
    const vw = this.canvas.clientWidth / this.cam.zoom;
    const vh = this.canvas.clientHeight / this.cam.zoom;
    const W = this.cols * T + T / 2;
    const H = this.rows * T;
    this.cam.x = Math.max(
      Math.min(0, (W - vw) / 2),
      Math.min(this.cam.x, Math.max(W - vw, (W - vw) / 2)),
    );
    this.cam.y = Math.max(
      Math.min(0, (H - vh) / 2),
      Math.min(this.cam.y, Math.max(H - vh, (H - vh) / 2)),
    );
  }

  private bind(): void {
    const c = this.canvas;
    c.addEventListener('pointerdown', (e) => {
      c.setPointerCapture(e.pointerId);
      this.drag = { x: e.clientX, y: e.clientY, cx: this.cam.x, cy: this.cam.y, moved: false };
    });
    c.addEventListener('pointermove', (e) => {
      if (this.drag === undefined) return;
      const dx = e.clientX - this.drag.x;
      const dy = e.clientY - this.drag.y;
      if (Math.abs(dx) + Math.abs(dy) > 4) this.drag.moved = true;
      if (this.drag.moved) {
        this.cam.x = this.drag.cx - dx / this.cam.zoom;
        this.cam.y = this.drag.cy - dy / this.cam.zoom;
        this.clamp();
      }
    });
    c.addEventListener('pointerup', (e) => {
      const d = this.drag;
      this.drag = undefined;
      if (d?.moved === true) return;
      const r = c.getBoundingClientRect();
      this.click(e.clientX - r.left, e.clientY - r.top);
    });
    c.addEventListener(
      'wheel',
      (e) => {
        e.preventDefault();
        this.zoomBy(e.deltaY < 0 ? 1.25 : 0.8);
      },
      { passive: false },
    );
  }

  private click(sx: number, sy: number): void {
    let best: Hit | undefined;
    let bestD = 16;
    for (const h of this.hits) {
      const d = Math.hypot(h.x - sx, h.y - sy);
      if (d < bestD) {
        best = h;
        bestD = d;
      }
    }
    if (best !== undefined) {
      this.handlers.onPerson(best.id);
      return;
    }
    const wx = sx / this.cam.zoom + this.cam.x;
    const wy = sy / this.cam.zoom + this.cam.y;
    const row = Math.floor(wy / T);
    const col = Math.floor((wx - (row & 1) * (T / 2)) / T);
    if (row < 0 || row >= this.rows || col < 0 || col >= this.cols) {
      this.handlers.onTown(undefined);
      return;
    }
    const owner = this.tileOwner[row * this.cols + col] ?? 0;
    this.handlers.onTown(owner > 0 ? owner - 1 : undefined);
  }

  tooltipAt(sx: number, sy: number): string {
    const wx = sx / this.cam.zoom + this.cam.x;
    const wy = sy / this.cam.zoom + this.cam.y;
    const row = Math.floor(wy / T);
    const col = Math.floor((wx - (row & 1) * (T / 2)) / T);
    if (row < 0 || row >= this.rows || col < 0 || col >= this.cols) return '';
    const i = row * this.cols + col;
    const biome = this.game.biomeNames[this.game.biomeAt(i)] ?? '';
    const owner = this.tileOwner[i] ?? 0;
    return owner > 0 ? `${biome} · land of ${this.game.townNames[owner - 1] ?? ''}` : biome;
  }

  // ---------------------------------------------------------------- per-refresh data

  /** Re-reads towns and a sample of the living people (a few times a second, not every frame). */
  refresh(): void {
    this.towns = this.game.towns();
    const next = new Map<number, Person[]>();
    for (const town of this.towns) {
      const ids = this.game.townPeople(town.index);
      const want = Math.min(26, Math.ceil(ids.length / 14));
      const picked: EntityId[] = [];
      for (let k = 0; k < want; k++) {
        const id = ids[Math.floor(((k + 0.5) * ids.length) / want)];
        if (id !== undefined) picked.push(id);
      }
      const f = this.game.followed;
      if (f !== 0 && ids.includes(f) && !picked.includes(f)) picked.push(f);
      next.set(
        town.index,
        picked.map((id) => ({
          id,
          sex: this.game.sexOf(id),
          age: this.game.ageOf(id),
          lin: this.game.linOf(id),
        })),
      );
    }
    this.people = next;
    this.lastTownRefresh = this.game.tick;
  }

  // ---------------------------------------------------------------- drawing

  private charId(p: Person): { id: string; walk: string; scale: number } {
    const names = this.sprites.cast[p.sex === 0 ? 0 : 1];
    const base = names[hash(p.lin) % Math.max(1, names.length)] ?? 'mara';
    const find = (suffix: string): string | undefined =>
      this.sprites.find('character_', `${base}-${suffix}`);
    const stage = p.age < 13 ? 'youth' : p.age >= 55 ? 'elder' : 'adult';
    const idle = find(`${stage}_idle`) ?? find('adult_idle') ?? '';
    const walk = `${(find('adult_idle') ?? '').replace('_idle', '')}_walk`;
    return { id: idle, walk, scale: p.age < 6 ? 0.55 : p.age < 13 ? 0.78 : 1 };
  }

  draw(timeSec: number): void {
    const c = this.canvas;
    const dpr = Math.min(2, window.devicePixelRatio || 1);
    const w = c.clientWidth;
    const h = c.clientHeight;
    if (c.width !== Math.floor(w * dpr) || c.height !== Math.floor(h * dpr)) {
      c.width = Math.floor(w * dpr);
      c.height = Math.floor(h * dpr);
      this.clamp();
    }
    const ctx = this.ctx;
    const z = this.cam.zoom;
    ctx.setTransform(dpr * z, 0, 0, dpr * z, -this.cam.x * dpr * z, -this.cam.y * dpr * z);
    ctx.imageSmoothingEnabled = false;
    ctx.fillStyle = '#1d3446';
    ctx.fillRect(this.cam.x - 4, this.cam.y - 4, w / z + 8, h / z + 8);

    const frame = Math.floor(timeSec * 3) % 4;
    const r0 = Math.max(0, Math.floor(this.cam.y / T) - 1);
    const r1 = Math.min(this.rows - 1, Math.ceil((this.cam.y + h / z) / T));
    const c0 = Math.max(0, Math.floor(this.cam.x / T) - 1);
    const c1 = Math.min(this.cols - 1, Math.ceil((this.cam.x + w / z) / T));
    for (let row = r0; row <= r1; row++)
      for (let col = c0; col <= c1; col++) {
        const i = row * this.cols + col;
        if (this.isLand[i] === 1) continue;
        const name = this.touchesLand(i) ? WATER[1] : WATER[0];
        const id = this.sprites.frames(name)[frame] ?? name;
        this.sprites.draw(ctx, id, col * T + (row & 1) * (T / 2), row * T);
      }
    ctx.drawImage(this.land, 0, 0);

    if (this.showTerritory) {
      for (let row = r0; row <= r1; row++)
        for (let col = c0; col <= c1; col++) {
          const owner = this.tileOwner[row * this.cols + col] ?? 0;
          if (owner === 0) continue;
          ctx.fillStyle = `${TOWN_COLORS[(owner - 1) % TOWN_COLORS.length] ?? '#fff'}55`;
          ctx.fillRect(col * T + (row & 1) * (T / 2), row * T, T, T);
        }
    }

    this.drawTowns(ctx, timeSec);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    this.drawLabels(ctx);
    this.drawLight(ctx, w, h);
  }

  private touchesLand(i: number): boolean {
    return this.neighbours(i).some((n) => this.isLand[n] === 1);
  }

  private drawTowns(ctx: CanvasRenderingContext2D, time: number): void {
    const houses = [
      'building_coastal_village_house-a_intact',
      'building_highland_village_house-b_intact',
      'building_riverine_village_house-c_intact',
      'building_ashland_village_house-d_intact',
    ];
    const smoke = this.sprites.frames('effect_volcanic_origins_smoke-a');
    type Item = { y: number; run: () => void };
    const items: Item[] = [];
    this.hits = [];
    for (const town of this.towns) {
      const c = this.px(town.tile);
      const spots = this.spots.get(town.index) ?? [];
      const nHouses = Math.min(spots.length, 3 + Math.floor(town.population / 40));
      items.push({
        y: c.y + T,
        run: () => {
          this.sprites.draw(ctx, 'building_harbor_town_market-a_intact', c.x, c.y);
          if (town.population > 250)
            this.sprites.draw(
              ctx,
              'building_riverine_institutions_civic-a_intact',
              c.x + T * 0.7,
              c.y - T * 0.4,
            );
        },
      });
      for (let k = 0; k < nHouses; k++) {
        const s = spots[k];
        if (s === undefined) continue;
        const id = houses[hash(k * 7 + town.index) % houses.length] ?? houses[0] ?? '';
        items.push({
          y: s.y + T,
          run: () => {
            this.sprites.draw(ctx, id, s.x, s.y);
            if (k % 3 === 0)
              this.sprites.draw(
                ctx,
                smoke[Math.floor(time * 2 + k) % smoke.length] ?? '',
                s.x + 2,
                s.y - 16,
              );
          },
        });
      }
      const folks = this.people.get(town.index) ?? [];
      folks.forEach((p, k) => {
        const anchor = k < spots.length ? spots[k] : spots[k % Math.max(1, spots.length)];
        const base = anchor ?? c;
        const phase = hash(p.lin) % 628;
        const ox = Math.sin(time * 0.55 + phase) * 7 + ((hash(p.lin * 3) % 13) - 6);
        const oy = Math.cos(time * 0.43 + phase * 1.7) * 4;
        const vx = Math.cos(time * 0.55 + phase);
        const x = base.x + T / 2 + ox;
        const y = base.y + T * 0.95 + oy;
        const ch = this.charId(p);
        const walkFrames = this.sprites.frames(ch.walk);
        const id =
          walkFrames.length > 1 && p.age >= 13
            ? (walkFrames[Math.floor(time * 4 + phase) % walkFrames.length] ?? ch.id)
            : ch.id;
        const followed = p.id === this.game.followed;
        items.push({
          y,
          run: () => {
            if (followed) {
              ctx.strokeStyle = '#ffe28a';
              ctx.lineWidth = 1.2;
              ctx.beginPath();
              ctx.ellipse(x, y, 9, 4, 0, 0, Math.PI * 2);
              ctx.stroke();
            } else {
              ctx.fillStyle = 'rgba(0,0,0,0.25)';
              ctx.beginPath();
              ctx.ellipse(x, y, 6 * ch.scale, 2.5, 0, 0, Math.PI * 2);
              ctx.fill();
            }
            this.sprites.draw(ctx, id, x - (T * ch.scale) / 2, y - T * ch.scale, ch.scale, vx < 0);
          },
        });
        const z = this.cam.zoom;
        this.hits.push({
          x: (x - this.cam.x) * z,
          y: (y - 8 * ch.scale - this.cam.y) * z,
          id: p.id,
        });
      });
    }
    items.sort((a, b) => a.y - b.y);
    for (const it of items) it.run();

    const sel = this.towns.find((t) => t.index === this.selectedTown);
    if (sel !== undefined) {
      const p = this.px(sel.tile);
      ctx.strokeStyle = '#ffe28a';
      ctx.lineWidth = 1;
      ctx.setLineDash([3, 3]);
      ctx.beginPath();
      ctx.arc(p.x + T / 2, p.y + T / 2, T * 2.6, 0, Math.PI * 2);
      ctx.stroke();
      ctx.setLineDash([]);
    }
  }

  private drawLabels(ctx: CanvasRenderingContext2D): void {
    ctx.font = 'bold 12px ui-monospace, Menlo, Consolas, monospace';
    ctx.textAlign = 'center';
    for (const town of this.towns) {
      const p = this.px(town.tile);
      const sx = (p.x + T / 2 - this.cam.x) * this.cam.zoom;
      const sy = (p.y - T * 1.3 - this.cam.y) * this.cam.zoom;
      const text = `${this.game.townNames[town.index] ?? ''} · ${town.population}`;
      ctx.lineWidth = 3;
      ctx.strokeStyle = 'rgba(15,20,18,0.9)';
      ctx.strokeText(text, sx, sy);
      ctx.fillStyle = town.index === this.selectedTown ? '#ffe28a' : '#f2ebdd';
      ctx.fillText(text, sx, sy);
    }
  }

  private drawLight(ctx: CanvasRenderingContext2D, w: number, h: number): void {
    const clock = this.game.clock();
    if (this.speedDays <= 1) {
      const hr = clock.hour;
      const night = hr >= 21 || hr < 5 ? 1 : hr >= 18 ? (hr - 17) / 4 : hr < 7 ? (7 - hr) / 2 : 0;
      if (night > 0) {
        ctx.fillStyle = `rgba(12,22,52,${(0.5 * Math.min(1, night)).toFixed(3)})`;
        ctx.fillRect(0, 0, w, h);
      }
    }
    if (clock.season === 'Winter') {
      ctx.fillStyle = 'rgba(170,200,255,0.12)';
      ctx.fillRect(0, 0, w, h);
    } else if (clock.season === 'Autumn') {
      ctx.fillStyle = 'rgba(255,140,50,0.07)';
      ctx.fillRect(0, 0, w, h);
    }
  }

  get lastRefresh(): number {
    return this.lastTownRefresh;
  }
}
