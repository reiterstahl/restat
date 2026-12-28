// Dibuja las láminas del README en los dos idiomas. Necesita Playwright y las capturas:
//   for l in es en; do
//     dev/cargo.sh run --release --example capturas -- capturas/$l 2 $l
//     dev/cargo.sh run --release --example capturas -- target/x6/$l 6 $l
//   done
//   NODE_PATH=<node_modules con playwright> CHROMIUM=<navegador, opcional> node dev/laminas/laminas.cjs
const { chromium } = require("playwright");
(async () => {
  const b = await chromium.launch({ executablePath: process.env.CHROMIUM });
  for (const lang of ["es", "en"]) {
    const p = await b.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 1.5 });
    await p.goto(`file://${__dirname}/laminas.html?${lang}`);
    await p.waitForLoadState("networkidle");
    await p.evaluate(() => document.fonts.ready);
    for (const id of ["portada", "lectura", "identidad", "temas"])
      await p.locator(`#${id}`).screenshot({ path: `${__dirname}/../../docs/${lang}/${id}.png`, omitBackground: true });
  }
  await b.close();
})();
