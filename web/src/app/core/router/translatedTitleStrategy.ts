import { Injectable, inject } from '@angular/core';
import { TitleStrategy, type RouterStateSnapshot } from '@angular/router';
import { TranslocoService } from '@jsverse/transloco';
import { PageTitle } from './pageTitle';

/**
 * Route titles are translation keys (`login.title`); a route without one leaves the title to its screen, which names
 * the action or record it shows (`PageTitle`).
 */
@Injectable()
export class TranslatedTitleStrategy extends TitleStrategy {
  private readonly pageTitle = inject(PageTitle);
  private readonly transloco = inject(TranslocoService);

  override updateTitle(snapshot: RouterStateSnapshot): void {
    const key = this.buildTitle(snapshot);
    if (key !== undefined) {
      this.pageTitle.show(key === '' ? null : this.transloco.translate(key));
    }
  }
}
