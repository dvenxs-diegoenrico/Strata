/* Browser persistence and startup. All simulation and rendering live in Rust. */
const saveKey = "strata.partida.v1";
const storageBridge = {
  name: "strata",
  version: 1,
  register_plugin(imports) {
    imports.env.strata_web_save = (offset, length) => {
      try {
        const bytes = new Uint8Array(wasm_memory.buffer, offset, length);
        const chunks = [];
        for (let cursor = 0; cursor < bytes.length; cursor += 8192) {
          chunks.push(String.fromCharCode(...bytes.subarray(cursor, cursor + 8192)));
        }
        localStorage.setItem(saveKey, btoa(chunks.join("")));
        return 1;
      } catch {
        return 0;
      }
    };
    imports.env.strata_web_size = () => {
      try {
        const data = localStorage.getItem(saveKey);
        if (!data) return 0;
        return Math.floor(data.length * 3 / 4) - (data.endsWith("==") ? 2 : Number(data.endsWith("=")));
      } catch {
        return -1;
      }
    };
    imports.env.strata_web_load = (offset, length) => {
      try {
        const data = atob(localStorage.getItem(saveKey) || "");
        if (data.length !== length) return 0;
        const bytes = new Uint8Array(wasm_memory.buffer, offset, length);
        for (let i = 0; i < length; i++) bytes[i] = data.charCodeAt(i);
        return 1;
      } catch {
        return 0;
      }
    };
  },
  on_init() {
    document.querySelector("#status").hidden = true;
    document.documentElement.dataset.strata = "ready";
  },
};

miniquad_add_plugin(storageBridge);
load("strata-native.wasm");
