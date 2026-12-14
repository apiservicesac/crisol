import { Injectable } from '@angular/core';
import type { PreloadingStrategy, Route } from '@angular/router';
import { of, type Observable } from 'rxjs';

/** Loads the code of the routes marked `preload` right after the first page, so signing in does not wait for it. */
@Injectable({ providedIn: 'root' })
export class FlaggedRoutePreloading implements PreloadingStrategy {
  static readonly data = { preload: true };

  preload(route: Route, load: () => Observable<unknown>): Observable<unknown> {
    return route.data?.['preload'] === true ? load() : of(null);
  }
}
