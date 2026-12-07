import { Injectable } from '@angular/core';
import type { ActionStackEntry, RecordReference } from './actionStackEntry';

/**
 * The web client URL, Odoo 19's grammar under `/crisol`: one `[activeId/]path[/resId|new]` group per entry of
 * the breadcrumb stack, e.g. `/crisol/contacts/5/companies/3`. `/crisol` alone is the home screen.
 */
@Injectable({ providedIn: 'root' })
export class CrisolUrl {
  static readonly root = '/crisol';
  static readonly newRecord = 'new';
  private static readonly prefix = 'crisol';
  private static readonly pathPattern = /^[a-z][a-z0-9_-]*$/;
  private static readonly idPattern = /^[1-9][0-9]*$/;
  private static readonly reservedPrefixes = ['m-', 'action-'];

  serialize(stack: readonly ActionStackEntry[]): string {
    const segments = stack.flatMap((entry, index) => {
      const previous = index > 0 ? stack[index - 1] : undefined;
      let activeId = entry.activeId;
      let path: string | null = entry.path;
      if (activeId === previous?.resId) {
        activeId = null;
      }
      if (previous?.path === entry.path && previous.resId === null && entry.activeId === previous.activeId) {
        path = null;
        activeId = null;
      }
      return [activeId, path, entry.resId].filter((segment) => segment !== null).map(String);
    });
    return [CrisolUrl.root, ...segments].join('/');
  }

  /** The stack of a URL path (query and fragment are ignored); null when it is not a Crisol URL. */
  parse(url: string): ActionStackEntry[] | null {
    const [path = ''] = url.split(/[?#]/);
    const [empty, prefix, ...segments] = path.replace(/\/$/, '').split('/');
    if (empty !== '' || prefix !== CrisolUrl.prefix) {
      return null;
    }
    return this.parseSegments(segments);
  }

  /** The stack of the segments after `/crisol`; null when one of them is not part of the grammar. */
  parseSegments(segments: readonly string[]): ActionStackEntry[] | null {
    const isAction = (index: number) => {
      const segment = segments[index];
      return segment !== undefined && CrisolUrl.isActionPath(segment);
    };
    const stack: ActionStackEntry[] = [];
    for (const [index, segment] of segments.entries()) {
      if (isAction(index)) {
        const entry: ActionStackEntry = {
          path: segment,
          activeId: CrisolUrl.id(segments[index - 1]),
          resId: CrisolUrl.record(segments[index + 1]),
        };
        if (entry.resId !== null) {
          stack.push({ ...entry, resId: null });
        }
        stack.push(entry);
      } else if (!CrisolUrl.belongsToAction(segment, isAction(index - 1), isAction(index + 1))) {
        return null;
      }
    }
    return stack;
  }

  private static isActionPath(segment: string): boolean {
    return (
      CrisolUrl.pathPattern.test(segment) &&
      segment !== CrisolUrl.newRecord &&
      !CrisolUrl.reservedPrefixes.some((prefix) => segment.startsWith(prefix))
    );
  }

  /** A record segment is the record of the action before it or the active id of the action after it. */
  private static belongsToAction(segment: string, afterAction: boolean, beforeAction: boolean): boolean {
    if (segment === CrisolUrl.newRecord) {
      return afterAction;
    }
    return CrisolUrl.idPattern.test(segment) && (afterAction || beforeAction);
  }

  private static id(segment: string | undefined): number | null {
    return segment !== undefined && CrisolUrl.idPattern.test(segment) ? Number(segment) : null;
  }

  private static record(segment: string | undefined): RecordReference | null {
    return segment === CrisolUrl.newRecord ? CrisolUrl.newRecord : CrisolUrl.id(segment);
  }
}
