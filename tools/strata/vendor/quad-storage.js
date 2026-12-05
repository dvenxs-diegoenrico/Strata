var ctx = null;
var memory;

params_set_mem = function (wasm_memory, _wasm_exports) {
    memory = wasm_memory;
    ctx = {};
}

params_register_js_plugin = function (importObject) {
    importObject.env.quad_storage_length = function () {
        return localStorage.length;
    }
    importObject.env.quad_storage_has_key = function (i) {
        return +(localStorage.key(i) != null);
    }
    importObject.env.quad_storage_key = function (i) {
        return js_object(localStorage.key(i));
    }
    importObject.env.quad_storage_has_value = function (key) {
        try {
            return +(localStorage.getItem(get_js_object(key)) != null);
        } catch {
            return 0;
        }
    }
    importObject.env.quad_storage_get = function (key) {
        try {
            return js_object(localStorage.getItem(get_js_object(key)));
        } catch {
            return js_object(null);
        }
    }
    importObject.env.quad_storage_set = function (key, value) {
        try {
            localStorage.setItem(get_js_object(key), get_js_object(value));
        } catch {
            // The Rust host checks whether the write persisted.
        }
    }
    importObject.env.quad_storage_remove = function (key) {
        localStorage.removeItem(get_js_object(key));
    }
    importObject.env.quad_storage_clear = function () {
        localStorage.clear();
    }
}

miniquad_add_plugin({
    register_plugin: params_register_js_plugin,
    on_init: params_set_mem,
    name: "quad_storage",
    version: 65536
});
