/** Loads the packed art (assets/packed) and hands out crops, animations and data-URL images. */
interface Rect {
  readonly sheet: string;
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}
interface Manifest {
  readonly assets: readonly (Rect & { readonly id: string })[];
  readonly animations: readonly {
    readonly name: string;
    readonly frames: readonly string[];
    readonly fps: number;
  }[];
}

export class Sprites {
  private readonly rects = new Map<string, Rect>();
  private readonly anims = new Map<string, readonly string[]>();
  private readonly sheets = new Map<string, HTMLImageElement>();
  private readonly urls = new Map<string, string>();
  /** Character base names grouped by sex (0 female, 1 male) as they appear in the cast. */
  readonly cast: Record<0 | 1, string[]> = { 0: [], 1: [] };

  private constructor(manifest: Manifest) {
    for (const a of manifest.assets) this.rects.set(a.id, a);
    for (const a of manifest.animations) this.anims.set(a.name, a.frames);
  }

  static async load(base: string): Promise<Sprites> {
    const manifest = (await (await fetch(`${base}/manifest.json`)).json()) as Manifest;
    const s = new Sprites(manifest);
    await Promise.all(
      ['sprites', 'portraits', 'icons', 'ui'].map(
        (name) =>
          new Promise<void>((resolve, reject) => {
            const img = new Image();
            img.onload = () => {
              s.sheets.set(`${name}.png`, img);
              resolve();
            };
            img.onerror = () => reject(new Error(`cannot load ${name}.png`));
            img.src = `${base}/${name}.png`;
          }),
      ),
    );
    // Cast order follows the first idle sprite of each name; the first six are women in the starter cast, then men.
    const female = new Set(['mara', 'sela', 'nia', 'lumi', 'yara', 'zuri']);
    for (const id of s.rects.keys()) {
      const m = /^character_[a-z]+_[a-z]+_([a-z]+)-adult_idle$/.exec(id);
      if (m?.[1] !== undefined) s.cast[female.has(m[1]) ? 0 : 1].push(m[1]);
    }
    return s;
  }

  has(id: string): boolean {
    return this.rects.has(id);
  }

  /** Full id of `<category>_<culture>_<era>_<name>-<suffix>` style assets by (prefix, suffix) search. */
  find(prefix: string, suffix: string): string | undefined {
    for (const id of this.rects.keys()) if (id.startsWith(prefix) && id.endsWith(suffix)) return id;
    return undefined;
  }

  frames(name: string): readonly string[] {
    return this.anims.get(name) ?? [name];
  }

  draw(
    ctx: CanvasRenderingContext2D,
    id: string,
    dx: number,
    dy: number,
    scale = 1,
    flip = false,
  ): void {
    const r = this.rects.get(id);
    const img = r === undefined ? undefined : this.sheets.get(r.sheet);
    if (r === undefined || img === undefined) return;
    if (flip) {
      ctx.save();
      ctx.translate(dx + r.w * scale, dy);
      ctx.scale(-1, 1);
      ctx.drawImage(img, r.x, r.y, r.w, r.h, 0, 0, r.w * scale, r.h * scale);
      ctx.restore();
    } else ctx.drawImage(img, r.x, r.y, r.w, r.h, dx, dy, r.w * scale, r.h * scale);
  }

  /** A crisp PNG data URL of one asset at integer `scale` (cached), for <img> in panels. */
  url(id: string, scale: number): string {
    const key = `${id}@${scale}`;
    const hit = this.urls.get(key);
    if (hit !== undefined) return hit;
    const r = this.rects.get(id);
    if (r === undefined) return '';
    const c = document.createElement('canvas');
    c.width = r.w * scale;
    c.height = r.h * scale;
    const ctx = c.getContext('2d');
    if (ctx === null) return '';
    ctx.imageSmoothingEnabled = false;
    this.draw(ctx, id, 0, 0, scale);
    const url = c.toDataURL();
    this.urls.set(key, url);
    return url;
  }
}
