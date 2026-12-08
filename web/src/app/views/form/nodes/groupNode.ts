import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, input, type TemplateRef } from '@angular/core';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { ArchElementReader } from '../../../core/arch/archElementReader';
import { AddressNode } from './addressNode';
import { LabeledRowNode } from './labeledRowNode';

/**
 * One entry of a group: a node, an address label with its address block, or a label with the `o_row` of elements it
 * names (each one row).
 */
interface GroupEntry {
  element: ArchElement;
  address: ArchElement | null;
  row: ArchElement | null;
}

/** `<group>`: nested groups become columns; fields inside get a label column. */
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
  /** Odoo's address label (`o_td_label`) and the address block after it share one row, as a label and its `o_row`. */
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
