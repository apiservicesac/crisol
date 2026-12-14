import { Injectable } from '@angular/core';
import type { MetadataStore } from './metadataStore';

/** Metadata kept in the browser's IndexedDB; without it (a private window that refuses it) nothing is kept. */
@Injectable({ providedIn: 'root' })
export class IndexedDbMetadataStore implements MetadataStore {
  static readonly databaseName = 'crisol-metadata';
  static readonly storeName = 'entries';
  static readonly versionIndex = 'version';
  private database: Promise<IDBDatabase | null> | null = null;

  async get(version: string, key: string): Promise<unknown> {
    const store = await this.store('readonly');
    return store
      ? IndexedDbMetadataStore.request(store.get([version, key])).then((entry) => this.valueOf(entry))
      : undefined;
  }

  async put(version: string, key: string, value: unknown): Promise<void> {
    const store = await this.store('readwrite');
    await (store ? IndexedDbMetadataStore.request(store.put({ version, key, value })) : undefined);
  }

  async keepOnly(version: string): Promise<void> {
    const store = await this.store('readwrite');
    if (!store) {
      return;
    }
    const others = await IndexedDbMetadataStore.request(
      store.index(IndexedDbMetadataStore.versionIndex).getAllKeys(IDBKeyRange.upperBound(version, true)),
    );
    const newer = await IndexedDbMetadataStore.request(
      store.index(IndexedDbMetadataStore.versionIndex).getAllKeys(IDBKeyRange.lowerBound(version, true)),
    );
    const keys: IDBValidKey[] = [...(others ?? []), ...(newer ?? [])];
    await Promise.all(keys.map((key) => IndexedDbMetadataStore.request(store.delete(key))));
  }

  private valueOf(entry: unknown): unknown {
    return typeof entry === 'object' && entry !== null && 'value' in entry ? entry.value : undefined;
  }

  private async store(mode: IDBTransactionMode): Promise<IDBObjectStore | null> {
    const database = await this.open();
    try {
      return (
        database?.transaction(IndexedDbMetadataStore.storeName, mode).objectStore(IndexedDbMetadataStore.storeName) ??
        null
      );
    } catch {
      return null;
    }
  }

  private open(): Promise<IDBDatabase | null> {
    this.database ??= new Promise((resolve) => {
      try {
        const opening = indexedDB.open(IndexedDbMetadataStore.databaseName, 1);
        opening.onupgradeneeded = () => {
          const store = opening.result.createObjectStore(IndexedDbMetadataStore.storeName, {
            keyPath: ['version', 'key'],
          });
          store.createIndex(IndexedDbMetadataStore.versionIndex, 'version');
        };
        opening.onsuccess = () => {
          resolve(opening.result);
        };
        opening.onerror = () => {
          resolve(null);
        };
      } catch {
        resolve(null);
      }
    });
    return this.database;
  }

  private static request<Result>(request: IDBRequest<Result>): Promise<Result | undefined> {
    return new Promise((resolve) => {
      request.onsuccess = () => {
        resolve(request.result);
      };
      request.onerror = () => {
        resolve(undefined);
      };
    });
  }
}
