/** Read a secret from env, trying aliases when the primary name is unset. */
export function resolveSecret(
  env: NodeJS.ProcessEnv,
  primary: string,
  aliases: readonly string[] = [],
): string {
  const value = resolveOptionalSecret(env, primary, aliases);
  if (value !== undefined) {
    return value;
  }
  throw new Error(
    `Missing required environment variable ${primary} (aliases: ${aliases.join(", ") || "none"})`,
  );
}

/** Read an optional secret from env, trying aliases when the primary name is unset. */
export function resolveOptionalSecret(
  env: NodeJS.ProcessEnv,
  primary: string,
  aliases: readonly string[] = [],
): string | undefined {
  const candidates = [primary, ...aliases];
  for (const name of candidates) {
    const value = env[name]?.trim();
    if (value) {
      return value;
    }
  }
  return undefined;
}
