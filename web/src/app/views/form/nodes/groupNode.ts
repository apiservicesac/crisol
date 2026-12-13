import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input, type TemplateRef } from '@angular/core';
import type { ArchElement } from '../../../core/api/types/archElement';
import { ArchElementReader } from '../../../core/arch/archElementReader';
import { AddressNode } from './addressNode';
import { LabeledRowNode } from './labeledRowNode';

interface GroupEntry {
  element: ArchElement;
  address: ArchElement | null;
  row: ArchElement | null;
}

@Component({
  selector: 'crisol-group-node',
  imports: [AddressNode, LabeledRowNode, NgTemplateOutlet],
  template: `
    <div [class]="hasColumns() ? 'grid gap-x-10 md:grid-cols-2' : 'flex flex-col gap-0.5'">
      @if (node().attrs['string']; as title) {
        <h3
          class="mb-2 border-b border-line pb-1.5 text-xs font-semibold tracking-[0.05em] text-muted uppercase md:col-span-2"
          [class.mt-4]="!hasColumns()"
        >
          {{ title }}
        </h3>
      }
      @for (entry of entries(); track $index) {
        @if (entry.address; as address) {
          <crisol-address-node [labelNode]="entry.element" [node]="address" />
        } @else if (entry.row; as row) {
          <crisol-labeled-row-node [labelNode]="entry.element" [node]="row" [childTemplate]="childTemplate()" />
        } @else {
          <ng-container
            *ngTemplateOutlet="
              childTemplate();
              context: { $implicit: entry.element, display: hasColumns() ? 'block' : 'row' }
            "
          />
        }
      }
    </div>
  `,
  host: { class: 'block clear-both', '[class.mt-4.5]': 'hasColumns()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class GroupNode {
  readonly node = input.required<ArchElement>();
  readonly childTemplate = input.required<TemplateRef<unknown>>();

  protected readonly children = computed(() => ArchElementReader.children(this.node()));
  protected readonly hasColumns = computed(() => this.children().some((child) => child.tag === 'group'));
  protected readonly entries = computed(() => {
    const entries: GroupEntry[] = [];
    const children = this.children();
    for (let position = 0; position < children.length; position++) {
      const element = children[position];
      const next = children[position + 1];
      if (element && AddressNode.isLabel(element) && next && AddressNode.isAddress(next)) {
        entries.push({ element, address: next, row: null });
        position++;
      } else if (element && LabeledRowNode.isLabel(element) && next && LabeledRowNode.isRow(next)) {
        entries.push({ element, address: null, row: next });
        position++;
      } else if (element) {
        entries.push({ element, address: null, row: null });
      }
    }
    return entries;
  });
}
