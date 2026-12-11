import type { Type } from '@angular/core';

export interface AddonDefinition {
  module?: string;
  load: () => Promise<Type<unknown>>;
}
