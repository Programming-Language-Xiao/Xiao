import { createHash } from 'node:crypto';
import { realpathSync } from 'node:fs';
import { createConnection } from 'node:net';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const directory = realpathSync(fileURLToPath(new URL('.', import.meta.url)));
const projectPath = process.platform === 'win32' ? directory.toLowerCase() : directory;
const project = 'xiao-27-db-services-' + createHash('sha256').update(projectPath).digest('hex').slice(0, 12);
const composeFile = join(directory, 'docker-compose.yml');
const usage = 'Usage: bun run db:services [up | check | down | verify [--keep] [-- command [args...]]]';
const fixtureEnv = {
  XIAO_DB_POSTGRES_DSN: 'postgresql://xiao_fixture:xiao_pg_fixture_password@127.0.0.1:15432/xiao_fixture',
  XIAO_DB_MYSQL_DSN: 'mysql://xiao_fixture:xiao_mysql_fixture_password@127.0.0.1:13306/xiao_fixture',
  XIAO_DB_REDIS_DSN: 'redis://127.0.0.1:16379/0',
};

async function run(argv, { capture = false, env, signal } = {}) {
  signal?.throwIfAborted();
  const child = Bun.spawn(argv, {
    stdin: capture ? 'ignore' : 'inherit',
    stdout: capture ? 'pipe' : 'inherit',
    stderr: 'inherit',
    env,
    signal,
  });
  const [code, output] = await Promise.all([
    child.exited,
    capture ? new Response(child.stdout).text() : '',
  ]);
  if (code !== 0) throw new Error(`${argv[0]} exited with code ${code}`);
  return output.trim();
}

function compose(args, options) {
  return run(['docker', 'compose', '--project-name', project, '--file', composeFile, ...args], {
    env: { ...process.env, COMPOSE_DISABLE_ENV_FILE: '1', COMPOSE_REMOVE_ORPHANS: 'false' },
    ...options,
  });
}

function checkPort(port) {
  return new Promise((resolve, reject) => {
    const address = `127.0.0.1:${port}`;
    const socket = createConnection({ host: '127.0.0.1', port });
    socket.setTimeout(3_000, () => socket.destroy(new Error('connection timed out')));
    socket.once('error', error => reject(new Error(`${address}: ${error.message}`)));
    socket.once('connect', () => {
      socket.destroy();
      resolve(address);
    });
  });
}

async function check(signal) {
  const statuses = await compose(['ps', '--all', '--format', '{{.Service}} {{.Health}}'], { capture: true, signal });
  const statusLines = statuses.split(/\r?\n/u);
  console.log(statuses);
  for (const service of ['postgres', 'mysql', 'redis', 'loopback']) {
    if (!statusLines.includes(service + ' healthy')) {
      throw new Error(service + ' is not healthy');
    }
  }
  const exec = (service, script) => compose(['exec', '-T', service, 'sh', '-ec', script], {
    capture: true,
    signal,
  });

  // Each official client reaches its service through the TCP relay.
  const postgres = await exec('postgres', `
    export PGPASSWORD="$POSTGRES_PASSWORD"
    psql -X -h loopback -U "$POSTGRES_USER" -d "$POSTGRES_DB" -v ON_ERROR_STOP=1 -Atc 'SELECT version()'
  `);
  console.log(`PostgreSQL SELECT version() => ${postgres}`);
  if (!/^PostgreSQL 18\.7(?:\s|$)/u.test(postgres)) throw new Error('Expected PostgreSQL 18.7');

  const mysql = await exec('mysql', `
    export MYSQL_PWD="$MYSQL_PASSWORD"
    mysql --no-defaults --protocol=TCP -h loopback -u "$MYSQL_USER" -D "$MYSQL_DATABASE" -Nse 'SELECT VERSION()'
  `);
  console.log(`MySQL SELECT VERSION() => ${mysql}`);
  if (mysql !== '8.4.13') throw new Error('Expected MySQL 8.4.13');

  const redis = await exec('redis', `
    redis-cli -2 -e -h loopback PING
    redis-cli -2 -e -h loopback INFO server
  `);
  const lines = redis.split(/\r?\n/u);
  console.log(`Redis RESP2 PING => ${lines[0]}`);
  console.log(`Redis INFO server => ${lines.filter(line => /^redis_(version|mode):/u.test(line)).join(' ')}`);
  if (lines[0] !== 'PONG' || !lines.includes('redis_version:8.4.10') || !lines.includes('redis_mode:standalone')) {
    throw new Error('Expected Redis 8.4.10 standalone and RESP2 PONG');
  }

  const addresses = await Promise.all([15432, 13306, 16379].map(checkPort));
  console.log(`Host TCP => ${addresses.join(', ')}`);
}

async function main(args) {
  const [action = 'verify', ...options] = args;
  const keep = action === 'verify' && options[0] === '--keep';
  if (keep) options.shift();
  const [separator, ...command] = options;
  if (!['up', 'check', 'down', 'verify'].includes(action) ||
      (options.length && (action !== 'verify' || separator !== '--' || !command.length))) {
    console.error(usage);
    process.exitCode = 2;
    return;
  }

  console.log(`Compose project: ${project}`);
  if (action === 'check') return check();
  if (action === 'down') return compose(['down', '--volumes']);

  const controller = new AbortController();
  const abort = () => controller.abort(new Error('Database fixture interrupted'));
  process.on('SIGINT', abort);
  process.on('SIGTERM', abort);

  let passed = false;
  try {
    await compose(['up', '--detach', '--wait', '--wait-timeout', '150', '--pull', 'missing'], {
      signal: controller.signal,
    });
    await check(controller.signal);
    if (command.length) {
      await run(command, { env: { ...process.env, ...fixtureEnv }, signal: controller.signal });
    }
    controller.signal.throwIfAborted();
    passed = true;
  } catch (error) {
    console.error(error);
    process.exitCode = 1;
    await compose(['logs', '--no-color', '--tail', '80'], { signal: AbortSignal.timeout(10_000) })
      .catch(console.error);
  } finally {
    try {
      if (!passed || (action === 'verify' && !keep)) await compose(['down', '--volumes']);
    } finally {
      process.off('SIGINT', abort);
      process.off('SIGTERM', abort);
    }
  }
}

try {
  await main(process.argv.slice(2));
} catch (error) {
  console.error(error);
  process.exitCode = 1;
}
