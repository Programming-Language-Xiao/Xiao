import { createHash } from 'node:crypto';
import { chmodSync, mkdirSync, mkdtempSync, realpathSync, readdirSync, rmdirSync, unlinkSync, writeFileSync } from 'node:fs';
import { createConnection } from 'node:net';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const directory = realpathSync(fileURLToPath(new URL('.', import.meta.url)));
const projectPath = process.platform === 'win32' ? directory.toLowerCase() : directory;
const project = 'xiao-27-db-services-' + createHash('sha256').update(projectPath).digest('hex').slice(0, 12);
const composeFile = join(directory, 'docker-compose.yml');
const redisTlsFile = join(directory, 'redis-tls.yml');
const redisTlsEnabled = process.env.XIAO_DB_SERVICES_REDIS_TLS === '1';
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

function compose(args, options, tlsDirectory) {
  const files = tlsDirectory ? ['--file', composeFile, '--file', redisTlsFile] : ['--file', composeFile];
  return run(['docker', 'compose', '--project-name', project, ...files, ...args], {
    env: { ...process.env, XIAO_DB_REDIS_TLS_DIR: tlsDirectory ?? '', COMPOSE_DISABLE_ENV_FILE: '1', COMPOSE_REMOVE_ORPHANS: 'false' },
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

async function check(signal, tlsDirectory) {
  const statuses = await compose(['ps', '--all', '--format', '{{.Service}} {{.Health}}'], { capture: true, signal }, tlsDirectory);
  const statusLines = statuses.split(/\r?\n/u);
  console.log(statuses);
  const services = ['postgres', 'mysql', 'redis', 'loopback'];
  if (tlsDirectory) services.push('redis-tls');
  for (const service of services) {
    if (!statusLines.includes(service + ' healthy')) {
      throw new Error(service + ' is not healthy');
    }
  }
  const exec = (service, script) => compose(['exec', '-T', service, 'sh', '-ec', script], {
    capture: true,
    signal,
  }, tlsDirectory);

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

  const ports = [15432, 13306, 16379];
  if (tlsDirectory) {
    const reply = await exec('redis-tls', 'redis-cli -2 -e --tls --sni redis.xiao.test --cacert /fixture/root.pem -h loopback -p 6380 PING');
    if (reply !== 'PONG') throw new Error('Expected Redis RESP2 TLS PONG');
    console.log('Redis RESP2 TLS PING => PONG');
    ports.push(16380);
  }
  const addresses = await Promise.all(ports.map(checkPort));
  console.log(`Host TCP => ${addresses.join(', ')}`);
}

async function mysqlEvidence(signal, tlsDirectory) {
  // Use only the worktree's initialized volume. The private key never leaves the container.
  const certificate = (await compose(['exec', '-T', '--user', 'mysql', 'mysql', 'sh', '-ec', String.raw`
    cd /var/lib/mysql
    umask 077
    stage=$(mktemp -d ./xiao-mysql-tls.XXXXXX)
    trap 'rm -rf -- "$stage"' EXIT
    printf '%s\n' 'subjectAltName=DNS:mysql.xiao.test' 'extendedKeyUsage=serverAuth' > "$stage/extensions"
    openssl req -new -newkey rsa:2048 -nodes -subj /CN=mysql.xiao.test \
      -keyout "$stage/server-key.pem" -out "$stage/server.csr" 2>/dev/null
    openssl x509 -req -in "$stage/server.csr" -CA ca.pem -CAkey ca-key.pem \
      -CAserial "$stage/serial" -CAcreateserial -days 1 -sha256 -extfile "$stage/extensions" \
      -out "$stage/server-cert.pem" 2>/dev/null
    mv "$stage/server-key.pem" server-key.pem
    mv "$stage/server-cert.pem" server-cert.pem
    openssl x509 -in ca.pem -outform DER | base64 -w0
  `], { capture: true, signal }, tlsDirectory)).replace(/\0+$/u, '').trim();
  if (!/^[A-Za-z0-9+/]+={0,2}$/u.test(certificate)) throw new Error('Invalid MySQL fixture certificate output');

  await compose(['exec', '-T', 'mysql', 'sh', '-ec', String.raw`
    MYSQL_PWD="$MYSQL_ROOT_PASSWORD" mysql --no-defaults --protocol=SOCKET -u root "$MYSQL_DATABASE" <<'SQL'
    ALTER INSTANCE RELOAD TLS;
    CREATE TABLE IF NOT EXISTS mysql_items (
      id INT PRIMARY KEY, label VARCHAR(100) CHARACTER SET utf8mb4, payload MEDIUMBLOB
    ) ENGINE=InnoDB;
    CREATE TABLE IF NOT EXISTS mysql_limits (id INT PRIMARY KEY) ENGINE=InnoDB;
    CREATE TABLE IF NOT EXISTS mysql_blobs (id INT PRIMARY KEY, payload MEDIUMBLOB) ENGINE=InnoDB;
    TRUNCATE mysql_items;
    INSERT INTO mysql_items VALUES (1, 'fixture', X'00FF');
    TRUNCATE mysql_limits;
    SET SESSION cte_max_recursion_depth = 1030;
    INSERT INTO mysql_limits (id) WITH RECURSIVE seq AS (
      SELECT 1 AS id UNION ALL SELECT id + 1 FROM seq WHERE id < 1025
    ) SELECT id FROM seq;
    TRUNCATE mysql_blobs;
    INSERT INTO mysql_blobs VALUES (1, REPEAT('a', 262143)), (2, REPEAT('b', 262144)), (3, REPEAT('c', 262145));
    DROP USER IF EXISTS 'xiao_mysql_tls'@'%';
    CREATE USER 'xiao_mysql_tls'@'%' IDENTIFIED WITH caching_sha2_password BY 'xiao_mysql_tls_fixture_password' REQUIRE SSL;
    GRANT SELECT, INSERT, UPDATE, DELETE, CREATE TEMPORARY TABLES ON xiao_fixture.* TO 'xiao_mysql_tls'@'%';
    SQL
  `.replace(/^    /gmu, '')], { signal }, tlsDirectory);
  return { XIAO_DB_MYSQL_FIXTURE_CA: certificate };
}

async function prepareRedisTls(tlsDirectory, signal) {
  const openssl = (...args) => run(['openssl', ...args], { signal });
  const root = join(tlsDirectory, 'root.pem');
  const rootKey = join(tlsDirectory, 'root.key');
  const serverKey = join(tlsDirectory, 'server.key');
  const request = join(tlsDirectory, 'server.csr');
  const extensions = join(tlsDirectory, 'server.ext');
  await openssl('req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-days', '1', '-subj', '/CN=Xiao Redis fixture CA',
    '-addext', 'basicConstraints=critical,CA:TRUE', '-keyout', rootKey, '-out', root);
  await openssl('req', '-newkey', 'rsa:2048', '-nodes', '-subj', '/CN=redis.xiao.test', '-keyout', serverKey, '-out', request);
  writeFileSync(extensions, 'subjectAltName=DNS:redis.xiao.test\nextendedKeyUsage=serverAuth\n');
  await openssl('x509', '-req', '-in', request, '-CA', root, '-CAkey', rootKey, '-set_serial', '1', '-days', '1',
    '-extfile', extensions, '-out', join(tlsDirectory, 'server.pem'));
  await openssl('x509', '-in', root, '-outform', 'DER', '-out', join(tlsDirectory, 'root.der'));
  unlinkSync(rootKey);
  writeFileSync(join(tlsDirectory, 'users.acl'), [
    'user default on >xiao_redis_fixture_password ~xiao:* +ping +get +set +del',
    'user readonly on >xiao_redis_acl_password ~xiao:* +ping +get +mget +exists +ttl',
    '',
  ].join('\n'));
  // The unprivileged Redis container reads the short-lived server key and ACL through a read-only mount.
  chmodSync(serverKey, 0o644);
  chmodSync(tlsDirectory, 0o755);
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
  if (action === 'down') return compose(['down', '--volumes', '--remove-orphans']);
  if (redisTlsEnabled && (action !== 'verify' || keep || !command.length)) {
    throw new Error('The Redis TLS fixture requires verify -- <command> without --keep');
  }

  const controller = new AbortController();
  const abort = () => controller.abort(new Error('Database fixture interrupted'));
  process.on('SIGINT', abort);
  process.on('SIGTERM', abort);

  let passed = false;
  let tlsDirectory;
  try {
    if (redisTlsEnabled) {
      const target = join(directory, '..', '..', '..', 'target');
      mkdirSync(target, { recursive: true });
      tlsDirectory = mkdtempSync(join(target, 'db-services-redis-tls-'));
      await prepareRedisTls(tlsDirectory, controller.signal);
    }
    await compose(['up', '--detach', '--wait', '--wait-timeout', '150', '--pull', 'missing'], {
      signal: controller.signal,
    }, tlsDirectory);
    await check(controller.signal, tlsDirectory);
    if (command.length) {
      const { signal } = controller;
      const mysqlEnv = process.env.XIAO_DB_MYSQL_TLS === '1' ? await mysqlEvidence(signal, tlsDirectory) : {};
      const redisEnv = tlsDirectory ? { XIAO_DB_REDIS_ROOT_DER: join(tlsDirectory, 'root.der') } : {};
      await run(command, { env: { ...process.env, ...fixtureEnv, ...mysqlEnv, ...redisEnv }, signal });
    }
    controller.signal.throwIfAborted();
    passed = true;
  } catch (error) {
    console.error(error);
    process.exitCode = 1;
    await compose(['logs', '--no-color', '--tail', '80'], { signal: AbortSignal.timeout(10_000) }, tlsDirectory)
      .catch(console.error);
  } finally {
    try {
      if (!passed || (action === 'verify' && !keep)) await compose(['down', '--volumes'], {}, tlsDirectory);
    } finally {
      if (tlsDirectory) {
        for (const file of readdirSync(tlsDirectory)) unlinkSync(join(tlsDirectory, file));
        rmdirSync(tlsDirectory);
      }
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
