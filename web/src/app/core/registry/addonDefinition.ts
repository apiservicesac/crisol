import type { Type } from '@angular/core';

/**
 * What every registry entry has: the server module it belongs to (it only shows while that module is installed,
 * as the session tells) and its component, loaded on first use in its own chunk.
 */
export interface AddonDefinition {
  /** The server module (`mail`); always there without one. */
  module?: string;
  load: () => Promise<Type<unknown>>;
}
