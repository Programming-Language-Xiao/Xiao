import assert from 'node:assert/strict';
import { createConnection } from 'node:net';
import { SQL } from 'bun';

function fixtureUrl(name) {
  const dsn = process.env[name];
  assert(dsn, `Missing ${name}. Run this smoke via bun run db:services verify -- ...`);
  const url = new URL(dsn);
  assert.equal(url.hostname, '127.0.0.1', `${name} must use the fixture loopback address`);
  return url;
}

for (const [service, variable] of [
  ['PostgreSQL', 'XIAO_DB_POSTGRES_DSN'],
  ['MySQL', 'XIAO_DB_MYSQL_DSN'],
]) {
  const sql = new SQL({ url: fixtureUrl(variable).href, max: 1, connectionTimeout: 5 });
  try {
    const [{ fixture_value }] = await sql`SELECT 1 AS fixture_value`;
    assert.equal(fixture_value, 1, `${service} SELECT 1`);
    console.log(`Host ${service} SELECT 1 => ${fixture_value}`);
  } finally {
    await sql.close({ timeout: 0 });
  }
}

const redis = fixtureUrl('XIAO_DB_REDIS_DSN');
const socket = createConnection({
  host: redis.hostname,
  port: Number(redis.port),
  signal: AbortSignal.timeout(5_000),
});
const pong = '+PONG\r\n';
let response = '';
try {
  socket.setEncoding('utf8');
  socket.write('*1\r\n$4\r\nPING\r\n');
  for await (const chunk of socket) {
    response += chunk;
    if (response.length >= pong.length || response.includes('\r\n')) break;
  }
  assert(response === pong, 'Unexpected Redis RESP2 PING response');
  console.log('Host Redis RESP2 PING => PONG');
} finally {
  socket.destroy();
}
