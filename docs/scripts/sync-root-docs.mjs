// docs/scripts/sync-root-docs.mjs
// 把仓库根的 CHANGELOG / CONTRIBUTING / SECURITY / LICENSE 同步成站点页面。
// 真相源在仓库根（README / 徽章 / 导航都指向那儿）；这里是生成物 ——
// 每次构建重新生成，避免站点页面停在空壳状态。
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..', '..');
const docs = resolve(here, '..');

const pairs = [
  ['CHANGELOG.md', 'CHANGELOG.md'],
  ['CONTRIBUTING.md', 'CONTRIBUTING.md'],
  ['SECURITY.md', 'SECURITY.md'],
  ['LICENSE', 'LICENSE.md'],
];

for (const [src, dest] of pairs) {
  const from = resolve(root, src);
  const to = resolve(docs, dest);
  if (!existsSync(from)) {
    console.warn('skip (no source): ' + src);
    continue;
  }
  let body = readFileSync(from, 'utf8');
  // 根文件里的相对链接 `](docs/x.md)` 在站点里要变成站点根路径 `](/x.md)`
  body = body.replace(/\]\(docs\//g, '](/');
  const banner =
    '<!-- 本文件由 docs/scripts/sync-root-docs.mjs 从仓库根 `' + src + '` 生成 —— 改根文件，别改这里。 -->\n\n';
  writeFileSync(to, banner + body, 'utf8');
  console.log('synced: ' + src + ' -> docs/' + dest);
}