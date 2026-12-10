// Renders the page to static HTML after `vite build`, so it reads with scripting off
// and search engines see the words. The client bundle then hydrates the same markup.
import { readFileSync, writeFileSync, rmSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { dirname, resolve } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const dist = resolve(here, 'dist');
const { render } = await import(pathToFileURL(resolve(here, 'dist-ssr/entry-server.js')).href);
const page = resolve(dist, 'index.html');
const html = readFileSync(page, 'utf8');
if (!html.includes('<!--app-->')) throw new Error('dist/index.html has no <!--app--> marker');
writeFileSync(page, html.replace('<!--app-->', render()));
rmSync(resolve(here, 'dist-ssr'), { recursive: true, force: true });
console.log('prerendered dist/index.html');
