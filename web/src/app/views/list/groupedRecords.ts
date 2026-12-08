import { computed, inject, type Signal } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { RecordApi } from '../../core/api/recordApi';
import type { Domain } from '../../core/api/types/domain';
import type { RecordGroup } from '../../core/api/types/readGroup';
import { ActionSearchContext } from '../search/actionSearchContext';
import { DomainAlgebra } from '../../core/arch/domainAlgebra';
import { CollectionState } from '../search/collectionState';
import { ScreenLoads } from '../shared/screenLoads';

export interface GroupRecordsSource {
  model: Signal<string>;
  baseDomain: Signal<Domain>;
  group: Signal<RecordGroup>;
  fieldNames: Signal<string[]>;
  order: Signal<string>;
  expanded: Signal<boolean>;
}

/** The records of one expanded group (the search domain AND the group's own domain), loaded on demand. */
export function injectGroupRecords(source: GroupRecordsSource) {
  const recordApi = inject(RecordApi);
  const searchContext = inject(ActionSearchContext, { optional: true });
  const query = injectQuery(() => ({
    ...recordApi.searchReadQuery(source.model(), {
      domain: DomainAlgebra.domainAnd([source.baseDomain(), source.group().domain]),
      fields: source.fieldNames(),
      ...(source.order() ? { order: source.order() } : {}),
      limit: CollectionState.pageSize,
      offset: 0,
      context: searchContext?.context() ?? {},
    }),
    enabled: source.expanded(),
  }));
  ScreenLoads.holdWhile(computed(() => query.isLoading()));
  return {
    query,
    records: computed(() => query.data()?.records ?? []),
  };
}
