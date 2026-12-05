/** Thin localStorage access; quota / private-mode failures are swallowed. */
export function getStored(key) {
  try {
    return globalThis.localStorage?.getItem(key) ?? null;
  } catch {
    return null;
  }
}

export function setStored(key, value) {
  globalThis.localStorage.setItem(key, value);
}
