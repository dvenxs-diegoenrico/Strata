// Gate 1: JSON Schema (Draft 2020-12) validation. Uses ajv when it is installed; otherwise a small
// built-in validator covering exactly the keywords schemas/world_rules.schema.json uses.
// Returns a list of { code, path, message }.

const typeOf = (v) => (v === null ? 'null' : Array.isArray(v) ? 'array' : Number.isInteger(v) ? 'integer' : typeof v);
const typeOk = (want, v) => want === typeOf(v) || (want === 'number' && typeof v === 'number');
const show = (v) => JSON.stringify(v);

function resolveRef(root, ref) {
  if (!ref.startsWith('#/')) throw new Error(`unsupported $ref ${ref}`);
  return ref.slice(2).split('/').reduce((node, key) => node[key], root);
}

function check(root, schema, v, path, errs) {
  if (schema.$ref) check(root, resolveRef(root, schema.$ref), v, path, errs);
  if ('const' in schema && show(v) !== show(schema.const)) {
    errs.push({ code: 'S101', path, message: `must equal ${show(schema.const)}, got ${show(v)}` });
  }
  if (schema.enum && !schema.enum.some((e) => show(e) === show(v))) {
    errs.push({ code: 'S102', path, message: `must be one of ${schema.enum.join(', ')}; got ${show(v)}` });
  }
  if (schema.not) {
    const sub = [];
    check(root, schema.not, v, path, sub);
    if (sub.length === 0) errs.push({ code: 'S103', path, message: `must not match ${show(schema.not)}` });
  }
  if (schema.type && !typeOk(schema.type, v)) {
    errs.push({ code: 'S104', path, message: `must be ${schema.type}, got ${typeOf(v)}` });
    return;
  }
  if (typeof v === 'string') {
    if (schema.minLength !== undefined && [...v].length < schema.minLength) {
      errs.push({ code: 'S105', path, message: `shorter than ${schema.minLength} chars` });
    }
    if (schema.maxLength !== undefined && [...v].length > schema.maxLength) {
      errs.push({ code: 'S106', path, message: `longer than ${schema.maxLength} chars (${[...v].length})` });
    }
    if (schema.pattern && !new RegExp(schema.pattern, 'u').test(v)) {
      errs.push({ code: 'S107', path, message: `${show(v)} does not match ${schema.pattern}` });
    }
  }
  if (typeof v === 'number') {
    if (schema.minimum !== undefined && v < schema.minimum) {
      errs.push({ code: 'S108', path, message: `${v} is below minimum ${schema.minimum}` });
    }
    if (schema.maximum !== undefined && v > schema.maximum) {
      errs.push({ code: 'S109', path, message: `${v} is above maximum ${schema.maximum}` });
    }
  }
  if (Array.isArray(v)) {
    if (schema.minItems !== undefined && v.length < schema.minItems) {
      errs.push({ code: 'S110', path, message: `needs at least ${schema.minItems} items, has ${v.length}` });
    }
    if (schema.maxItems !== undefined && v.length > schema.maxItems) {
      errs.push({ code: 'S111', path, message: `allows at most ${schema.maxItems} items, has ${v.length}` });
    }
    if (schema.uniqueItems && new Set(v.map(show)).size !== v.length) {
      errs.push({ code: 'S112', path, message: 'items must be unique' });
    }
    if (schema.items) v.forEach((item, i) => check(root, schema.items, item, `${path}/${i}`, errs));
  }
  if (typeOf(v) === 'object') {
    for (const key of schema.required ?? []) {
      if (!(key in v)) errs.push({ code: 'S113', path, message: `missing required property "${key}"` });
    }
    for (const [key, val] of Object.entries(v)) {
      const sub = schema.properties?.[key];
      if (sub) check(root, sub, val, `${path}/${key}`, errs);
      else if (schema.additionalProperties === false) {
        errs.push({ code: 'S114', path, message: `unknown property "${key}"` });
      }
    }
  }
  if (schema.oneOf) oneOf(root, schema.oneOf, v, path, errs);
}

// oneOf with a `kind` discriminator: report the errors of the branch the value names, not a
// wall of every branch's errors.
function oneOf(root, branches, v, path, errs) {
  const kinds = branches.map((b) => b.properties?.kind?.const);
  if (kinds.every((k) => k !== undefined) && typeOf(v) === 'object') {
    const i = kinds.indexOf(v.kind);
    if (i < 0) {
      errs.push({ code: 'S115', path, message: `"kind" must be one of ${kinds.join(', ')}; got ${show(v.kind)}` });
    } else {
      check(root, branches[i], v, path, errs);
    }
    return;
  }
  const passing = branches.filter((b) => {
    const sub = [];
    check(root, b, v, path, sub);
    return sub.length === 0;
  }).length;
  if (passing !== 1) errs.push({ code: 'S116', path, message: `must match exactly one schema, matched ${passing}` });
}

async function tryAjv(schema) {
  try {
    const { default: Ajv2020 } = await import('ajv/dist/2020.js');
    const ajv = new Ajv2020({ allErrors: true, strict: false });
    return ajv.compile(schema);
  } catch {
    return null;
  }
}

export async function validateSchema(schema, doc, { forceBuiltin = false } = {}) {
  const ajvFn = forceBuiltin ? null : await tryAjv(schema);
  if (ajvFn) {
    if (ajvFn(doc)) return { engine: 'ajv', errors: [] };
    return {
      engine: 'ajv',
      errors: ajvFn.errors.map((e) => ({ code: 'S100', path: e.instancePath || '/', message: e.message })),
    };
  }
  const errors = [];
  check(schema, schema, doc, '', errors);
  return { engine: 'builtin', errors: errors.map((e) => ({ ...e, path: e.path || '/' })) };
}
