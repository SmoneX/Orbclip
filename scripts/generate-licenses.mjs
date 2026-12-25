#!/usr/bin/env node
// Generates THIRD-PARTY-LICENSES.md from the resolved Cargo graph and the
// JavaScript packages bundled into the WebView. Run with --check in CI; the
// output must stay in sync with Cargo.toml / package.json.
//
// The Cargo graph is the UNION of the Windows and Linux target graphs, so the
// file is identical no matter which OS runs the generator and covers both
// shipped targets (macOS crates are not included yet).

import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const outFile = join(root, 'THIRD-PARTY-LICENSES.md');
const check = process.argv.includes('--check');

const LICENSE_FILE = /^(licen[cs]e|copying|notice)([.\-_].*)?$/i;
const TEXT_LIMIT = 400_000;

function readText(path) {
  try {
    if (statSync(path).size > TEXT_LIMIT) return '';
    return readFileSync(path, 'utf8');
  } catch {
    return '';
  }
}

function detectLabel(text, spdx) {
  const t = text.toLowerCase();
  if (t.includes('apache license') && t.includes('version 2.0')) return 'Apache License 2.0';
  if (t.includes('mozilla public license') && t.includes('version 2.0')) {
    return 'Mozilla Public License 2.0';
  }
  if (t.includes('permission is hereby granted, free of charge')) return 'MIT License';
  if (t.includes('redistribution and use in source and binary forms')) return 'BSD License';
  if (t.includes('permission to use, copy, modify, and/or distribute')) return 'ISC License';
  if (t.includes('unicode license')) return 'Unicode License';
  if (t.includes('zlib license')) return 'zlib License';
  return spdx || 'Other license';
}

// Copyright lines differ per crate, so they are removed before deduplicating
// otherwise-identical MIT/Apache texts. They are listed per component instead.
function normalize(text) {
  return text
    .replace(/\r\n/g, '\n')
    .replace(/^.*copyright.*$/gim, '')
    .replace(/\s+/g, ' ')
    .trim()
    .toLowerCase();
}

function licenseFiles(dir, licenseFile) {
  const files = [];
  if (licenseFile && existsSync(licenseFile)) files.push(licenseFile);
  if (dir && existsSync(dir)) {
    for (const entry of readdirSync(dir)) {
      const full = join(dir, entry);
      try {
        if (statSync(full).isFile() && LICENSE_FILE.test(entry)) files.push(full);
      } catch {
        // unreadable entry: ignore
      }
    }
  }
  return [...new Set(files)];
}

function copyrightLines(text) {
  return text
    .split('\n')
    .map((line) => line.trim())
    .filter((line) => /copyright/i.test(line))
    .map((line) => line.replace(/\s+$/, ''))
    .slice(0, 8);
}

const CARGO_TARGETS = ['x86_64-pc-windows-msvc', 'x86_64-unknown-linux-gnu'];

function cargoComponentsFor(target) {
  const raw = execFileSync(
    'cargo',
    [
      'metadata',
      '--format-version',
      '1',
      '--filter-platform',
      target,
      '--manifest-path',
      join(root, 'src-tauri', 'Cargo.toml')
    ],
    { encoding: 'utf8', maxBuffer: 128 * 1024 * 1024, stdio: ['ignore', 'pipe', 'inherit'] }
  );
  const meta = JSON.parse(raw);
  const byId = new Map(meta.packages.map((p) => [p.id, p]));
  const nodes = new Map(meta.resolve.nodes.map((n) => [n.id, n]));
  const rootId = meta.resolve.root;

  const seen = new Set();
  const queue = [rootId];
  while (queue.length) {
    const id = queue.pop();
    if (seen.has(id)) continue;
    seen.add(id);
    const node = nodes.get(id);
    if (!node) continue;
    for (const dep of node.deps) {
      // Cargo reports normal dependencies with kind: null (not "normal").
      if (dep.dep_kinds.some((k) => k.kind == null || k.kind === 'normal' || k.kind === 'build')) {
        queue.push(dep.pkg);
      }
    }
  }

  const components = [];
  for (const id of seen) {
    if (id === rootId) continue;
    const pkg = byId.get(id);
    if (!pkg) continue;
    const source =
      pkg.repository ||
      pkg.homepage ||
      (typeof pkg.source === 'string' && pkg.source.startsWith('git+')
        ? pkg.source.replace(/^git\+/, '').replace(/#.*$/, '')
        : 'https://crates.io/crates/' + pkg.name);
    components.push({
      name: pkg.name,
      version: pkg.version,
      license: pkg.license || 'UNKNOWN',
      source,
      dir: dirname(pkg.manifest_path),
      licenseFile: pkg.license_file || '',
      authors: (pkg.authors || []).join(', ')
    });
  }
  return components;
}

function cargoComponents() {
  const merged = new Map();
  for (const target of CARGO_TARGETS) {
    for (const component of cargoComponentsFor(target)) {
      const key = `${component.name}@${component.version}`;
      if (!merged.has(key)) merged.set(key, component);
    }
  }
  return [...merged.values()];
}

function npmComponents() {
  const pkgJson = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'));
  // Svelte and @tauri-apps/api are the only npm code that ends up in the
  // shipped WebView bundle; vite/typescript/svelte-check are build-only.
  const queue = ['svelte', '@tauri-apps/api'];
  const seen = new Set();
  const components = [];

  while (queue.length) {
    const name = queue.pop();
    if (seen.has(name)) continue;
    seen.add(name);
    const dir = join(root, 'node_modules', ...name.split('/'));
    const manifestPath = join(dir, 'package.json');
    if (!existsSync(manifestPath)) continue;
    const manifest = JSON.parse(readFileSync(manifestPath, 'utf8'));
    for (const dep of Object.keys(manifest.dependencies || {})) queue.push(dep);

    const repo =
      typeof manifest.repository === 'string'
        ? manifest.repository
        : manifest.repository && manifest.repository.url
          ? manifest.repository.url
          : 'https://www.npmjs.com/package/' + name;
    components.push({
      name,
      version: manifest.version || 'UNKNOWN',
      license: manifest.license || 'UNKNOWN',
      source: String(repo).replace(/^git\+/, '').replace(/\.git$/, ''),
      dir,
      licenseFile: '',
      authors: typeof manifest.author === 'string' ? manifest.author : ''
    });
  }
  return components;
}

function build() {
  const components = [...cargoComponents(), ...npmComponents()].sort(
    (a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version)
  );

  const groups = new Map();
  const notices = new Map();

  for (const component of components) {
    const files = licenseFiles(component.dir, component.licenseFile);
    const lines = [];
    for (const file of files) {
      const text = readText(file);
      if (!text) continue;
      lines.push(...copyrightLines(text));
      const key = createHash('sha256').update(normalize(text)).digest('hex');
      if (!groups.has(key)) {
        groups.set(key, {
          label: detectLabel(text, component.license),
          text: text.replace(/\r\n/g, '\n').trim(),
          usedBy: new Set()
        });
      }
      groups.get(key).usedBy.add(`${component.name} ${component.version}`);
    }
    if (lines.length || component.authors) {
      notices.set(component.name + ' ' + component.version, [
        ...new Set(lines.length ? lines : ['Copyright ' + component.authors])
      ]);
    }
  }

  const rows = components.map(
    (c) =>
      `| ${c.name} | ${c.version} | ${c.license} | ${c.source.replace(/\|/g, '\\|')} |`
  );

  const sections = [...groups.values()].sort((a, b) => a.label.localeCompare(b.label));
  const licenseSections = sections.map((group) => {
    const usedBy = [...group.usedBy].sort().join(', ');
    return [
      `### ${group.label}`,
      '',
      `Used by: ${usedBy}`,
      '',
      '```text',
      group.text,
      '```',
      ''
    ].join('\n');
  });

  const noticeLines = [...notices.entries()]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([name, lines]) => `- ${name}: ${lines.join(' / ')}`);

  return [
    '# Third-Party Licenses',
    '',
    'Generated by `scripts/generate-licenses.mjs`. Do not edit by hand.',
    'Covers Rust crates linked into the Windows and Linux builds, and the JavaScript',
    'bundled into the WebView (Svelte runtime and `@tauri-apps/api`).',
    '',
    `Components: ${components.length}`,
    '',
    '## Components',
    '',
    '| Component | Version | License | Source |',
    '|---|---|---|---|',
    ...rows,
    '',
    '## License texts',
    '',
    ...licenseSections,
    '## Copyright notices',
    '',
    ...noticeLines,
    ''
  ].join('\n');
}

const output = build();
const existing = existsSync(outFile) ? readFileSync(outFile, 'utf8') : '';

if (check) {
  if (output !== existing) {
    console.error('THIRD-PARTY-LICENSES.md is out of date. Run: node scripts/generate-licenses.mjs');
    process.exit(1);
  }
  console.log('THIRD-PARTY-LICENSES.md is up to date.');
} else {
  writeFileSync(outFile, output, 'utf8');
  console.log(`Wrote ${outFile}`);
}
