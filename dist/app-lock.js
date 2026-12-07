export const lockKey = 'mizan-app-lock-v1';

async function verifier(password, salt) {
  const secret = await crypto.subtle.importKey('raw',new TextEncoder().encode(password),'PBKDF2',false,['deriveBits']);
  const result = await crypto.subtle.deriveBits({name:'PBKDF2',salt,iterations:600000,hash:'SHA-256'},secret,256);
  return new Uint8Array(result);
}

export async function verifyLock(raw, password) {
  if (typeof raw !== 'string' || typeof password !== 'string' || password.length > 512) return false;
  let record;
  try { record = JSON.parse(raw); } catch { return false; }
  const bytes = (value, size) => Array.isArray(value) && value.length===size && value.every(byte=>Number.isInteger(byte)&&byte>=0&&byte<=255);
  if (record?.version!==1 || !bytes(record.salt,16) || !bytes(record.verifier,32)) return false;
  const guess = await verifier(password,Uint8Array.from(record.salt));
  let difference = 0;
  for (let i=0;i<guess.length;i++) difference |= guess[i]^record.verifier[i];
  return difference===0;
}

export async function createLock(password) {
  if (typeof password !== 'string' || !password.trim() || [...password].length < 8 || [...password].length > 256) {
    throw new Error('Use a password of 8 to 256 characters.');
  }
  const salt = crypto.getRandomValues(new Uint8Array(16));
  return JSON.stringify({version:1,salt:[...salt],verifier:[...await verifier(password,salt)]});
}
