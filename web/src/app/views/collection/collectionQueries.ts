import { ArchElementReader } from '../../core/arch/archElementReader';
import type { Signal } from '@angular/core';
import type { RecordApi } from '../../core/api/recordApi';
import type { Domain } from '../../core/api/types/domain';
import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import type { ArchElement } from '../../core/api/types/archElement';
import type { ViewType } from '../../core/api/types/viewType';
import { FieldPath } from '../../core/arch/fieldPath';
import { CardFields } from '../kanban/cardFields';
import type { ListColumn } from '../list/listColumn';
import { ListColumnBuilder } from '../list/listColumnBuilder';
import type { OptionalColumnChoice } from '../list/optionalColumnChoice';
import type { ActionSearchContext } from '../search/actionSearchContext';
import { CollectionState } from '../search/collectionState';

export interface CollectionQuerySource {
  model: Signal<string>;
  fields: Signal<FieldDescriptions>;
  domain: Signal<Domain>;
  state: Signal<CollectionState>;
  columnChoice: OptionalColumnChoice;
}

export class CollectionQueries {
  constructor(
    private readonly recordApi: RecordApi,
    private readonly searchContext: ActionSearchContext,
    private readonly source: CollectionQuerySource,
  ) {}

  allColumns(arch: ArchElement): ListColumn[] {
    return ListColumnBuilder.buildListColumns(arch, this.source.fields(), this.source.model());
  }

  shownColumns(arch: ArchElement): ListColumn[] {
    return this.source.columnChoice.shownOf(this.allColumns(arch));
  }

  fieldNames(viewType: ViewType, arch: ArchElement): string[] {
    const fields = this.source.fields();
    if (viewType === 'pivot' || viewType === 'graph' || viewType === 'calendar') {
      return ['id'];
    }
    if (viewType !== 'list') {
      return CardFields.buildCardFields(arch, fields).map((entry) => entry.name);
    }
    const names = new Set<string>();
    for (const column of this.shownColumns(arch)) {
      names.add(column.name);
      if (column.imageField) {
        names.add(column.imageField);
      }
      if (column.presentation.currencyField) {
        names.add(column.presentation.currencyField);
      }
      for (const dependency of column.field.depends ?? []) {
        names.add(FieldPath.root(dependency));
      }
    }
    for (const element of ArchElementReader.children(arch)) {
      if (element.tag === 'field' && element.attrs['column_invisible'] !== undefined && element.attrs['name']) {
        names.add(element.attrs['name']);
      }
    }
    return [...names].filter((name) => fields[name] !== undefined);
  }

  records(fieldNames: string[]) {
    const state = this.source.state();
    const order = state.order();
    return this.recordApi.searchReadQuery(this.source.model(), {
      domain: this.source.domain(),
      fields: fieldNames,
      ...(order ? { order } : {}),
      limit: CollectionState.pageSize,
      offset: state.offset(),
      count_limit: CollectionState.countLimit,
      context: this.searchContext.context(),
    });
  }

  groups(columns: readonly ListColumn[]) {
    return this.recordApi.readGroupQuery(this.source.model(), {
      domain: this.source.domain(),
      groupby: this.source.state().groupBy()?.groupBy ?? '',
      aggregates: columns.filter((column) => column.aggregate !== null).map((column) => column.name),
      context: this.searchContext.context(),
    });
  }
}
