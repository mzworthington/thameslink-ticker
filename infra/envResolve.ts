/** Read a secret from env, trying aliases when the primary name is unset. */
export function resolveSecret(
  env: NodeJS.ProcessEnv,
  primary: string,
  aliases: readonly string[] = [],
): string {
  const candidates = [primary, ...aliases];
  for (const name of candidates) {
    const value = env[name];
    if (value) {
      return value;
    }
  }
  throw new Error(
    `Missing required environment variable ${primary} (aliases: ${aliases.join(", ") || "none"}; hydrate via bws)`,
  );
}
