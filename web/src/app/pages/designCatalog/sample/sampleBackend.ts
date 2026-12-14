import { Injectable } from '@angular/core';
import type { Domain } from '../../../core/api/types/domain';
import type { WindowAction } from '../../../core/api/types/menuItem';
import type { FieldValue } from '../../../core/api/types/fieldValue';
import type { RecordValues } from '../../../core/api/types/recordValues';
import type { ServerRecord } from '../../../core/api/types/serverRecord';
import type { RecordGroup } from '../../../core/api/types/readGroup';
import { ServerJson } from '../../../core/api/serverJson';
import { SampleActions } from './data/sampleActions';
import { SampleModels } from './data/sampleModels';
import { SampleArchParser } from './sampleArchParser';
import { SampleDomainFilter } from './sampleDomainFilter';
import type { SampleModel } from './sampleModel';

@Injectable()
export class SampleBackend {
  private static readonly modelPath = /^\/models\/([^/]+)\/(.+)$/;
  private readonly models = new Map<string, SampleModel>(
    SampleModels.all().map((model): [string, SampleModel] => [model.name, model]),
  );

  answer(method: string, path: string, body: unknown): unknown {
    const route = path.split('?')[0] ?? path;
    if (route === '/navigation') {
      return { actions: SampleActions.all(), menus: [] };
    }
    if (route === '/reports') {
      return [];
    }
    const matched = SampleBackend.modelPath.exec(route);
    if (!matched) {
      return method === 'GET' ? [] : { ok: true };
    }
    const [, modelName = '', endpoint = ''] = matched;
    return this.modelAnswer(this.model(modelName), endpoint, ServerJson.isRecordObject(body) ? body : {});
  }

  action(path: string): WindowAction {
    const found = SampleActions.all().find((action) => action.path === path);
    if (!found) {
      throw new Error(`The design catalog has no sample action ${path}`);
    }
    return found;
  }

  private modelAnswer(model: SampleModel, endpoint: string, body: Record<string, unknown>): unknown {
    if (endpoint === 'fields') {
      return model.fields;
    }
    if (endpoint.startsWith('views/')) {
      const xml = model.views[endpoint.slice('views/'.length)] ?? `<${endpoint.slice('views/'.length)}/>`;
      return { xml_id: null, arch: SampleArchParser.parse(xml) };
    }
    switch (endpoint) {
      case 'search_read':
        return this.searchRead(model, body);
      case 'read':
        return { records: this.read(model, ServerJson.relationIds(body['ids'])) };
      case 'read_group':
        return this.readGroup(model, body);
      case 'name_search':
        return { results: this.nameSearch(model, typeof body['query'] === 'string' ? body['query'] : '') };
      case 'onchange':
        return { values: {} };
      case 'create': {
        const id = this.create(model, SampleBackend.values(body));
        return Array.isArray(body['fields']) ? { id, record: this.read(model, [id])[0] ?? null } : { id };
      }
      case 'write':
        this.write(model, ServerJson.relationIds(body['ids']), SampleBackend.values(body));
        return { ok: true };
      case 'unlink':
        return { ok: true };
      default:
        return { result: model.methods?.[endpoint.replace('call/', '')] ?? null };
    }
  }

  private model(name: string): SampleModel {
    let model = this.models.get(name);
    if (!model) {
      model = { name, fields: {}, views: {}, records: [] };
      this.models.set(name, model);
    }
    return model;
  }

  private searchRead(model: SampleModel, body: Record<string, unknown>): unknown {
    const found = this.search(model, body['domain']);
    const offset = typeof body['offset'] === 'number' ? body['offset'] : 0;
    const limit = typeof body['limit'] === 'number' ? body['limit'] : found.length;
    return { records: found.slice(offset, offset + limit), total: found.length, total_limited: false };
  }

  private search(model: SampleModel, domain: unknown): ServerRecord[] {
    const terms = Array.isArray(domain) ? ServerJson.trustServerJson<Domain>(domain) : [];
    const active = model.fields['active'] !== undefined;
    return model.records.filter(
      (record) =>
        SampleDomainFilter.matches(terms, record) &&
        (!active || record['active'] !== false || JSON.stringify(terms).includes('"active"')),
    );
  }

  private read(model: SampleModel, ids: number[]): ServerRecord[] {
    return model.records.filter((record) => ids.includes(record.id));
  }

  private readGroup(model: SampleModel, body: Record<string, unknown>): unknown {
    const groupBy = typeof body['groupby'] === 'string' ? (body['groupby'].split(':')[0] ?? '') : '';
    const aggregates = Array.isArray(body['aggregates'])
      ? body['aggregates'].filter((name): name is string => typeof name === 'string')
      : [];
    const records = this.search(model, body['domain']);
    const groups = new Map<string, RecordGroup>();
    for (const record of records) {
      const value = record[groupBy] ?? false;
      const key = JSON.stringify(Array.isArray(value) ? value[0] : value);
      const group = groups.get(key) ?? {
        value,
        label: this.groupLabel(model, groupBy, value),
        count: 0,
        aggregates: {},
        domain: [[groupBy, '=', Array.isArray(value) ? value[0] : value]],
      };
      group.count += 1;
      for (const name of aggregates) {
        const amount = record[name];
        group.aggregates[name] = Number(group.aggregates[name] ?? 0) + (typeof amount === 'number' ? amount : 0);
      }
      groups.set(key, group);
    }
    const totals: Record<string, number | undefined> = {};
    for (const name of aggregates) {
      totals[name] = records.reduce((sum, record) => {
        const amount = record[name];
        return sum + (typeof amount === 'number' ? amount : 0);
      }, 0);
    }
    return { groups: [...groups.values()], totals: { count: records.length, aggregates: totals } };
  }

  private groupLabel(model: SampleModel, fieldName: string, value: FieldValue): string {
    if (Array.isArray(value)) {
      return typeof value[1] === 'string' ? value[1] : String(value[0]);
    }
    const option = model.fields[fieldName]?.selection?.find(([key]) => key === value);
    return option ? option[1] : value === false || value === null ? 'None' : String(value);
  }

  private nameSearch(model: SampleModel, query: string): [number, string][] {
    return model.records
      .filter((record) =>
        String(record['name'] ?? '')
          .toLowerCase()
          .includes(query.toLowerCase()),
      )
      .slice(0, 8)
      .map((record) => [record.id, String(record['name'] ?? `#${record.id}`)]);
  }

  private create(model: SampleModel, values: RecordValues): number {
    const id = Math.max(0, ...model.records.map((record) => record.id)) + 1;
    const defaults = model.methods?.['default_get'];
    model.records.push({ ...(ServerJson.isRecordObject(defaults) ? defaults : {}), ...values, id });
    return id;
  }

  private write(model: SampleModel, ids: number[], values: RecordValues): void {
    for (const record of model.records.filter((candidate) => ids.includes(candidate.id))) {
      Object.assign(record, values);
    }
  }

  private static values(body: Record<string, unknown>): RecordValues {
    const values = body['values'];
    return ServerJson.isRecordObject(values) ? ServerJson.trustServerJson<RecordValues>(values) : {};
  }
}
