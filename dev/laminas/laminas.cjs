// Dibuja las láminas del README. Necesita Playwright:
//   dev/cargo.sh run --release --example capturas
//   dev/cargo.sh run --release --example capturas -- target/x6 6
//   NODE_PATH=<node_modules con playwright> CHROMIUM=<navegador, opcional> node dev/laminas/laminas.cjs
const { chromium } = require("playwright");
(async () => {
  const b = await chromium.launch({ executablePath: process.env.CHROMIUM });
  const p = await b.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 1.5 });
  await p.goto(`file://${__dirname}/laminas.html`);
  await p.evaluate(() => document.fonts.ready);
  for (const id of ["portada", "lectura", "identidad", "temas"])
    await p.locator(`#${id}`).screenshot({ path: `${__dirname}/../../docs/${id}.png`, omitBackground: true });
  await b.close();
})();
