import test from 'node:test';
import assert from 'node:assert/strict';
import {createLock,verifyLock} from '../dist/app-lock.js';

test('a browser app lock stores salted verifiers and accepts only the configured password', async () => {
  const password='Synthetic test password';
  const a=await createLock(password);
  const b=await createLock(password);
  assert.notEqual(a,b);
  assert.ok(!a.includes(password));
  assert.ok(await verifyLock(a,password));
  assert.equal(await verifyLock(a,'wrong password'),false);
  assert.equal(await verifyLock('invalid',password),false);
  await assert.rejects(createLock('small'));
});
