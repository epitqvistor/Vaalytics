/**
 * Dataset ↔ game client compatibility. The PoE 2 client names its build in the
 * log's User-Agent line (`poe2_production/tags/0.5.5g`). Older clients used a
 * different scheme (`tags/4.5.4f`); its mapping to game patches isn't documented,
 * so such tags are reported as "unknown" rather than guessed. The full release
 * (1.0.0, 2026-12-11) is expected to continue the `0.x` scheme as `1.0.0…`.
 */
import type { PartId } from "../data/types";

export type Compatibility =
  | { kind: "match"; clientPatch: string }
  | { kind: "different"; clientPatch: string; datasetPatch: string }
  | { kind: "unknown"; tag: string | null };

/** "0.5.5g" → "0.5.5", "1.0.0b" → "1.0.0"; anything not shaped like `0|1.<minor>.<patch>[letter]` → null (the old 4.x scheme too). */
export function patchFromClientTag(tag: string | null | undefined): string | null {
  const m = /^([01]\.\d+\.\d+)[a-z]?$/.exec(tag?.trim() ?? "");
  return m?.[1] ?? null;
}

export function compatibility(datasetPatch: string, clientTag: string | null | undefined): Compatibility {
  const clientPatch = patchFromClientTag(clientTag);
  if (!clientPatch) return { kind: "unknown", tag: clientTag ?? null };
  return clientPatch === datasetPatch ? { kind: "match", clientPatch } : { kind: "different", clientPatch, datasetPatch };
}

/**
 * Campaign parts the running game client no longer has. 1.0.0 patch notes
 * (2026-12-08): "Interludes removed. Their content has been moved elsewhere in
 * the game" — where to is not stated, so nothing is remapped; the Interludes are
 * only taken out of what can open or be recommended. Done objectives stay done.
 */
export const INTERLUDE_PARTS: readonly PartId[] = ["int1", "int2", "int3"];

const NONE: readonly PartId[] = [];

export function removedParts(compat: Compatibility | null): readonly PartId[] {
  if (!compat || compat.kind === "unknown") return NONE;
  return Number(compat.clientPatch.split(".")[0]) >= 1 ? INTERLUDE_PARTS : NONE;
}
