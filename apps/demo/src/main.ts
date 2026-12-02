import type { EntityId } from '@strata/sim';
import { Game } from './game';
import type { Preset } from './game';
import { Sprites } from './sprites';
import { SPEEDS, chronicle, goals, personCard, topBar, townCard } from './ui';
import { MapView } from './view';

const $ = <T extends HTMLElement>(id: string): T => {
  const el = document.getElementById(id);
  if (el === null) throw new Error(`missing #${id}`);
  return el as T;
};

let sprites: Sprites | undefined;
let game: Game | undefined;
let view: MapView | undefined;
let speed = 1;
let lastSpeed = 1;
let want = 0;
let lastFrame = 0;
let lastUi = -1;
let ended = false;
let toastUntil = 0;

function toast(text: string, ms = 3500): void {
  const el = $('toast');
  el.textContent = text;
  el.style.display = 'block';
  toastUntil = performance.now() + ms;
}

function setSpeed(i: number): void {
  speed = Math.max(0, Math.min(SPEEDS.length - 1, i));
  if (speed > 0) lastSpeed = speed;
  if (view !== undefined) view.speedDays = (SPEEDS[speed]?.ticks ?? 0) / 24;
  renderTop();
}

function renderTop(): void {
  if (game !== undefined) $('top').innerHTML = topBar(game, speed);
}

function renderPanels(): void {
  if (game === undefined || sprites === undefined || view === undefined) return;
  renderTop();
  $('townCard').innerHTML = townCard(game, view.selectedTown);
  $('personCard').innerHTML = personCard(game, sprites);
  $('chron').innerHTML = chronicle(game);
  $('goals').innerHTML = goals(game);
}

function follow(id: EntityId): void {
  if (game === undefined) return;
  game.follow(id);
  renderPanels();
  const lin = game.followedLin;
  if (lin !== 0) toast(`Following ${game.nameOfLineage(lin)}`, 1800);
}

function start(seed: number, preset: Preset): void {
  const status = $('status');
  status.textContent = 'Shaping the island…';
  setTimeout(() => {
    if (sprites === undefined) return;
    game = new Game(seed, preset);
    view = new MapView($<HTMLCanvasElement>('map'), game, sprites, {
      onPerson: follow,
      onTown: (i) => {
        if (view !== undefined) view.selectedTown = i;
        renderPanels();
      },
    });
    view.refresh();
    ended = false;
    want = 0;
    $('overlay').classList.add('hidden');
    setSpeed(1);
    renderPanels();
    (window as unknown as Record<string, unknown>).__strata = { game, view };
  }, 30);
}

function end(): void {
  if (game === undefined || ended) return;
  ended = true;
  setSpeed(0);
  const won = game.over === 'won';
  const o = $('overlay');
  o.classList.remove('hidden');
  o.querySelector('.panel')!.innerHTML =
    `<h1>${won ? 'A hundred years' : 'The island falls silent'}</h1>
    <p class="lead">${
      won
        ? `Your people endured. ${game.population} are alive, in ${game.maxDescent} generations of the longest family line.`
        : `The last villager has died, in year ${game.year}.`
    }</p>
    <div class="goal score"><b>Score</b><span class="big">${game.score()}</span></div>
    <div class="start"><button id="again">Play again</button></div>`;
  $('again').addEventListener('click', () => location.reload());
}

function frame(now: number): void {
  requestAnimationFrame(frame);
  if (game === undefined || view === undefined) return;
  const dt = Math.min(0.1, (now - lastFrame) / 1000);
  lastFrame = now;
  const perSec = SPEEDS[speed]?.ticks ?? 0;
  if (perSec > 0 && game.over === undefined) {
    want = Math.min(want + perSec * dt, perSec);
    const ran = game.advance(Math.floor(want), 11, () => performance.now());
    want -= ran;
  }
  if (game.over !== undefined) end();
  if (now - lastUi > 250) {
    lastUi = now;
    view.refresh();
    renderPanels();
    if (toastUntil > 0 && now > toastUntil) {
      $('toast').style.display = 'none';
      toastUntil = 0;
    }
  }
  view.draw(now / 1000);
}

function bind(): void {
  document.addEventListener('click', (e) => {
    const el = (e.target as HTMLElement).closest<HTMLElement>('[data-act]');
    if (el === null || game === undefined || view === undefined) return;
    const v = el.dataset.v ?? '';
    switch (el.dataset.act) {
      case 'speed':
        setSpeed(Number(v));
        break;
      case 'town':
        view.selectedTown = Number(v);
        view.centreOnTown(Number(v));
        renderPanels();
        break;
      case 'person':
        follow(Number(v) as EntityId);
        break;
      case 'unfollow':
        game.follow(0);
        game.followedLin = 0;
        renderPanels();
        break;
      case 'suggest': {
        const id = game.suggest(v as 'baby' | 'elder' | 'founder');
        if (id !== 0) follow(id);
        break;
      }
      case 'bless':
      case 'drought': {
        const ok = game.decree(Number(v), el.dataset.act === 'bless' ? 'bless' : 'drought');
        toast(
          ok
            ? el.dataset.act === 'bless'
              ? 'A bountiful year is decreed.'
              : 'The rains are withheld.'
            : 'Not enough providence.',
        );
        renderPanels();
        break;
      }
      default:
        break;
    }
  });
  document.addEventListener('keydown', (e) => {
    if (game === undefined || view === undefined || (e.target as HTMLElement).tagName === 'INPUT')
      return;
    const k = e.key.toLowerCase();
    if (k === ' ') {
      e.preventDefault();
      setSpeed(speed === 0 ? lastSpeed : 0);
    } else if (k >= '1' && k <= '5') setSpeed(Number(k));
    else if (k === '+' || k === '=') view.zoomBy(1.25);
    else if (k === '-') view.zoomBy(0.8);
    else if (k === 't') view.showTerritory = !view.showTerritory;
    else if (k === 'arrowleft' || k === 'a') view.pan(-40, 0);
    else if (k === 'arrowright' || k === 'd') view.pan(40, 0);
    else if (k === 'arrowup' || k === 'w') view.pan(0, -40);
    else if (k === 'arrowdown' || k === 's') view.pan(0, 40);
    else if (k === 'escape') {
      view.selectedTown = undefined;
      renderPanels();
    }
  });
  $('btnTerr').addEventListener('click', () => {
    if (view !== undefined) view.showTerritory = !view.showTerritory;
  });
  $('zoomIn').addEventListener('click', () => view?.zoomBy(1.25));
  $('zoomOut').addEventListener('click', () => view?.zoomBy(0.8));
  $('map').addEventListener('pointermove', (e) => {
    if (view === undefined) return;
    const r = $('map').getBoundingClientRect();
    $('tip').textContent = view.tooltipAt(e.clientX - r.left, e.clientY - r.top);
  });
  $('begin').addEventListener('click', () => {
    const seed = Math.max(0, Math.floor(Number($<HTMLInputElement>('seed').value) || 42));
    const preset = $<HTMLSelectElement>('preset').value === 'historical' ? 'historical' : 'gentle';
    $<HTMLButtonElement>('begin').disabled = true;
    start(seed, preset);
  });
}

async function boot(): Promise<void> {
  bind();
  const begin = $<HTMLButtonElement>('begin');
  begin.disabled = true;
  try {
    sprites = await Sprites.load('assets');
    $('status').textContent = 'Ready.';
    begin.disabled = false;
  } catch (err) {
    $('status').textContent = `Could not load the art: ${String(err)}`;
  }
  requestAnimationFrame(frame);
}

void boot();
