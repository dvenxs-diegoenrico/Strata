// Un taller del laboratorio: hace vivir una isla aparte, sin parar el juego, y contesta con sus medidas.
// Recibe [semilla, dados, años, dificultad, reglas bajas, reglas altas]; si algo falla contesta una lista vacía.
let taller;

onmessage = async ({ data }) => {
  try {
    if (!taller) {
      const archivo = await fetch("./taller.wasm");
      if (!archivo.ok) throw new Error(`taller.wasm: ${archivo.status}`);
      const { instance } = await WebAssembly.instantiate(await archivo.arrayBuffer(), {});
      taller = instance.exports;
    }
    const lectura = taller.vivir(...data);
    const medidas = new BigUint64Array(taller.memory.buffer, lectura, taller.medidas());
    postMessage(Array.from(medidas, Number));
  } catch (error) {
    console.error(error);
    postMessage([]);
  }
};
