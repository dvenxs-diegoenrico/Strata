const FEMALE = [
  'Mara',
  'Sela',
  'Nia',
  'Lumi',
  'Yara',
  'Zuri',
  'Edda',
  'Ila',
  'Runa',
  'Tilda',
  'Anwen',
  'Brisa',
  'Cora',
  'Dana',
  'Elsa',
  'Fenna',
  'Greta',
  'Hild',
  'Isra',
  'Jora',
  'Kaia',
  'Liv',
  'Mina',
  'Neve',
  'Orla',
  'Pia',
  'Reva',
  'Sunna',
  'Thea',
  'Una',
  'Vera',
  'Wren',
] as const;
const MALE = [
  'Tomas',
  'Iven',
  'Odo',
  'Kerr',
  'Brann',
  'Hale',
  'Alder',
  'Bram',
  'Cael',
  'Dorn',
  'Egil',
  'Finn',
  'Garr',
  'Holt',
  'Ivar',
  'Jory',
  'Knut',
  'Lorn',
  'Merek',
  'Nils',
  'Osric',
  'Pell',
  'Rurik',
  'Sten',
  'Torin',
  'Ulf',
  'Varn',
  'Wyl',
  'Yoren',
  'Zane',
  'Arne',
  'Bjorn',
] as const;

/** Small deterministic integer hash (display only: never feeds the simulation). */
export function hash(n: number): number {
  let h = Math.imul(n | 0, 0x9e3779b1) ^ 0x85ebca6b;
  h = Math.imul(h ^ (h >>> 15), 0x2c1b3c6d);
  h = Math.imul(h ^ (h >>> 12), 0x297a2d39);
  return (h ^ (h >>> 15)) >>> 0;
}

/** Given name for a lineage id; sex 0 = female, 1 = male. */
export function givenName(sex: number, lineage: number): string {
  const list = sex === 0 ? FEMALE : MALE;
  return list[hash(lineage) % list.length] ?? 'Anon';
}
