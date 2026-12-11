import { Injectable, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { ServerJson } from '../../../core/api/serverJson';

@Injectable()
export class SampleTranslator {
  private static readonly key = /designCatalog\.sample\.[A-Za-z0-9.]+[A-Za-z0-9]/g;
  private readonly transloco = inject(TranslocoService);

  translated<Value>(value: Value): Value {
    return ServerJson.trustServerJson<Value>(this.translate(value));
  }

  translate(value: unknown): unknown {
    if (typeof value === 'string') {
      return value.replace(SampleTranslator.key, (key) => this.transloco.translate(key));
    }
    if (Array.isArray(value)) {
      return value.map((item) => this.translate(item));
    }
    if (typeof value === 'object' && value !== null) {
      return Object.fromEntries(Object.entries(value).map(([name, item]) => [name, this.translate(item)]));
    }
    return value;
  }
}
