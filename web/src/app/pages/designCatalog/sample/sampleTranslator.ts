import { Injectable, inject } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';
import { ServerJson } from '../../../core/api/serverJson';

/**
 * The sample data names its labels by translation key (`designCatalog.sample.…`), as the server would send them in
 * the user's language: every key inside an answer becomes its text.
 */
@Injectable()
export class SampleTranslator {
  private static readonly key = /designCatalog\.sample\.[A-Za-z0-9.]+[A-Za-z0-9]/g;
  private readonly transloco = inject(TranslocoService);

  /** The same value with its keys translated: sample data stays of its declared type, as the server's JSON. */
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
