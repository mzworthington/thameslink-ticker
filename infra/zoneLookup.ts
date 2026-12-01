/** Arguments for `cloudflare.getZone` / `getZoneOutput` by DNS name. */
export function zoneLookupArgs(zoneName: string): { filter: { name: string } } {
  return { filter: { name: zoneName } };
}
