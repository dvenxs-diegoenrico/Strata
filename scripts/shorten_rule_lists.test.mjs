// node --test scripts/shorten_rule_lists.test.mjs   (no dependencies)
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { shorten } from './shorten_rule_lists.mjs';

const whole = (name, on) =>
  `const ${name}: CampaignOptions = CampaignOptions {\n${['careers', 'epidemics', 'diet', 'credit', 'codes']
    .map((rule) => `    ${rule}: ${on.includes(rule)},\n`)
    .join('')}};\n`;

test('a whole set keeps what it turns on and leans on NONE', () => {
  assert.equal(
    shorten(whole('BASE', ['careers', 'diet'])),
    'const BASE: CampaignOptions = CampaignOptions {\n    careers: true,\n    diet: true,\n    ..CampaignOptions::NONE\n};\n',
  );
});

test('a set that leans on another drops only the rules already off in it', () => {
  const next = 'const NEXT: CampaignOptions = CampaignOptions {\n    careers: false,\n    diet: false,\n    codes: true,\n    ..BASE\n};\n';
  assert.ok(shorten(whole('BASE', ['careers']) + next).endsWith('{\n    careers: false,\n    codes: true,\n    ..BASE\n};\n'));
});

test('what is off in ALL or in a set of another file stays written', () => {
  const text = 'let a = CampaignOptions {\n    credit: false,\n    ..CampaignOptions::ALL\n};\nlet b = CampaignOptions {\n    credit: false,\n    ..OTHER\n};\n';
  assert.equal(shorten(text), text);
});

test('values worked out elsewhere, NONE itself and other code stay as they are', () => {
  const text =
    'impl CampaignOptions {\n    pub const NONE: Self = Self {\n        epidemics: false,\n        diet: false,\n        credit: false,\n    };\n}\n' +
    'fn f(credit: bool) -> CampaignOptions {\n    CampaignOptions {\n        credit,\n        ..CampaignOptions::NONE\n    }\n}\n';
  assert.equal(shorten(text), text);
});

test('the lists carry no length, and running it twice changes nothing more', () => {
  const once = shorten(`pub const LAYERS: [Layer; 48] = [\n];\n${whole('BASE', [])}`);
  assert.match(once, /^pub const LAYERS: &\[Layer\] = &\[$/m);
  assert.equal(shorten(once), once);
});
