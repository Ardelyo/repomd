// Loads the engine out of index.html for the tests and the evaluation.
const html = require('node:fs').readFileSync(require('node:path').join(__dirname, 'index.html'), 'utf8');
new Function('module', html.match(/<script id="engine">([\s\S]*?)<\/script>/)[1])(module);
