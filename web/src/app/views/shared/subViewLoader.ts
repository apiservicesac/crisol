import { Injectable, computed, inject, signal, type Signal } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { ModelApi } from '../../core/api/modelApi';
import { RecordApi } from '../../core/api/recordApi';
import type { ArchElement } from '../../core/api/types/viewArch';
import { ArchElementReader } from '../../core/arch/archElementReader';
import { CardFields } from '../kanban/cardFields';
import type { CardField } from '../kanban/kanbanCard';
import { type ListColumn } from '../list/listColumn';
import { ListColumnBuilder } from '../list/listColumnBuilder';
import { ScreenLoads } from './screenLoads';

/** The relational field whose lines a sub-view shows. */
export interface SubViewSource {
  /** The related model. */
  relation: Signal<string>;
  /** The field's arch element, which may write its own `<list>` or `<kanban>`. */
  node: Signal<ArchElement>;
  ids: Signal<number[]>;
  /** `mode="kanban"`: the lines as cards; a list otherwise. */
  kanban: Signal<boolean>;
}

/**
 * The sub-view of a one2many or many2many: the field's own `<list>` or `<kanban>`, else the related model's primary
 * one, its columns or card fields and buttons, and the lines read with what they show (and what computed columns
 * depend on, for lines edited in place).
 */
@Injectable()
export class SubViewLoader {
  private readonly modelApi = inject(ModelApi);
  private readonly recordApi = inject(RecordApi);
  private readonly source = signal<SubViewSource | null>(null);

  private readonly relation = computed(() => this.source()?.relation() ?? '');
  private readonly kanban = computed(() => this.source()?.kanban() ?? false);
  private readonly ids = computed(() => this.source()?.ids() ?? []);
  private readonly subViewType = computed(() => (this.kanban() ? 'kanban' : 'list'));

  private readonly fieldsQuery = injectQuery(() => ({
    ...this.modelApi.fieldsQuery(this.relation()),
    enabled: this.relation() !== '',
  }));
  private readonly inlineArch = computed(() => {
    const node = this.source()?.node();
    return node
      ? (ArchElementReader.children(node).find((element) => element.tag === this.subViewType()) ?? null)
      : null;
  });
  private readonly viewQuery = injectQuery(() => ({
    ...this.modelApi.viewQuery(this.relation(), this.subViewType()),
    enabled: this.relation() !== '' && this.source() !== null && this.inlineArch() === null,
  }));

  readonly fields = computed(() => this.fieldsQuery.data() ?? {});
  readonly arch = computed(() => this.inlineArch() ?? this.viewQuery.data()?.arch ?? null);
  /** The list's columns, the ones hidden by default left out. */
  readonly columns = computed<ListColumn[]>(() => {
    const arch = this.arch();
    return arch && this.fieldsQuery.isSuccess() && !this.kanban()
      ? ListColumnBuilder.buildListColumns(arch, this.fields(), this.relation()).filter(
          (column) => column.optional !== 'hide',
        )
      : [];
  });
  readonly cardFields = computed<CardField[]>(() => {
    const arch = this.arch();
    return arch && this.kanban() ? CardFields.buildCardFields(arch, this.fields()) : [];
  });
  /** The buttons and links of the kanban's `<footer>`. */
  readonly cardButtons = computed(() => {
    const arch = this.arch();
    return arch ? CardFields.buildCardButtons(arch) : [];
  });

  private readonly lineFieldNames = computed(() => {
    const names = this.kanban()
      ? this.cardFields().map((cardField) => cardField.name)
      : this.columns().flatMap((column) => [
          column.name,
          ...(column.presentation.currencyField ? [column.presentation.currencyField] : []),
          ...(column.field.depends ?? []).map((dependency) => dependency.split('.')[0] ?? dependency),
        ]);
    return [...new Set(names)].filter((name) => this.fields()[name] !== undefined);
  });
  private readonly linesQuery = injectQuery(() => ({
    ...this.recordApi.readQuery(this.relation(), this.ids(), this.lineFieldNames()),
    enabled: this.ids().length > 0 && this.lineFieldNames().length > 0,
  }));

  readonly lines = computed(() => this.linesQuery.data() ?? []);
  /** The lines are still being read. */
  readonly pending = computed(() => this.ids().length > 0 && this.linesQuery.isPending());

  constructor() {
    ScreenLoads.holdWhile(computed(() => this.linesQuery.isLoading()));
  }

  /** Called once by the widget, from its constructor. */
  follow(source: SubViewSource): void {
    this.source.set(source);
  }
}
