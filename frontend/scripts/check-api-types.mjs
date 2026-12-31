// Fails when src/app/core/api/schema.d.ts is out of date with contracts/openapi.yaml.
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const committed = 'src/app/core/api/schema.d.ts';
const dir = mkdtempSync(join(tmpdir(), 'api-types-'));
const generated = join(dir, 'schema.d.ts');
const normalize = (text) => text.replace(/\r\n/g, '\n');

try {
  execFileSync(
    process.execPath,
    ['node_modules/openapi-typescript/bin/cli.js', '../contracts/openapi.yaml', '-o', generated],
    { stdio: 'inherit' },
  );
  if (normalize(readFileSync(generated, 'utf8')) !== normalize(readFileSync(committed, 'utf8'))) {
    console.error(`${committed} is out of date. Run "npm run api:types" and commit the result.`);
    process.exit(1);
  }
  console.log(`${committed} matches contracts/openapi.yaml.`);
} finally {
  rmSync(dir, { recursive: true, force: true });
}
