import { Injectable } from '@angular/core';
import { IndexedDbMetadataStore } from './indexedDbMetadataStore';

/** Where the web client keeps metadata between visits, under the metadata version it belongs to. */
@Injectable({ providedIn: 'root', useClass: IndexedDbMetadataStore })
export abstract class MetadataStore {
  abstract get(version: string, key: string): Promise<unknown>;
  abstract put(version: string, key: string, value: unknown): Promise<void>;
  abstract keepOnly(version: string): Promise<void>;
}
