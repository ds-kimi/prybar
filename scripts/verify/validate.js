// Runs the Khronos validator (npm gltf-validator) on one glb/gltf and prints its report as JSON.
const fs = require("fs");
const path = require("path");
const validator = require(require("child_process").execSync("npm root -g").toString().trim() + "/gltf-validator");

const file = process.argv[2];
if (!file) {
  console.error("usage: node validate.js <file.glb|file.gltf>");
  process.exit(2);
}
const bytes = new Uint8Array(fs.readFileSync(file));
// External resources (.bin, images) are resolved next to the file.
const dir = path.dirname(file);
validator
  .validateBytes(bytes, {
    uri: path.basename(file),
    externalResourceFunction: (uri) =>
      new Promise((ok, err) => fs.readFile(path.join(dir, decodeURIComponent(uri)), (e, d) => (e ? err(e) : ok(new Uint8Array(d))))),
  })
  .then((r) => {
    const i = r.issues;
    console.log(JSON.stringify({ errors: i.numErrors, warnings: i.numWarnings, infos: i.numInfos, hints: i.numHints, messages: i.messages.filter((m) => m.severity < 2).slice(0, 50), info: r.info }));
  })
  .catch((e) => {
    console.log(JSON.stringify({ errors: 1, fatal: String(e) }));
    process.exit(1);
  });
