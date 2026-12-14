import { ChangeDetectionStrategy, Component, computed, effect, inject, signal } from '@angular/core';
import { Router } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery, QueryClient } from '@tanstack/angular-query';
import { BrandApi } from '../../core/api/brandApi';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { SessionStore } from '../../core/session/sessionStore';
import { AuthAlert } from '../../design/authAlert/authAlert';
import { Button } from '../../design/button/button';
import { Input } from '../../design/input/input';
import { Skeleton } from '../../design/skeleton/skeleton';
import { PortalAccountApi } from './portalAccountApi';
import type { PortalDetails } from './portalDetails';

type TextField = Exclude<keyof PortalDetails, 'country_id'>;

@Component({
  selector: 'crisol-my-account-page',
  imports: [AuthAlert, Button, Input, Skeleton, TranslocoPipe],
  templateUrl: './myAccountPage.html',
  host: { class: 'block min-h-dvh bg-canvas' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MyAccountPage {
  protected readonly textFields: { name: TextField; label: string; type: string; autocomplete: string }[] = [
    { name: 'name', label: 'portal.name', type: 'text', autocomplete: 'name' },
    { name: 'email', label: 'portal.email', type: 'email', autocomplete: 'email' },
    { name: 'phone', label: 'portal.phone', type: 'tel', autocomplete: 'tel' },
    { name: 'vat', label: 'portal.vat', type: 'text', autocomplete: 'off' },
    { name: 'street', label: 'portal.street', type: 'text', autocomplete: 'street-address' },
    { name: 'city', label: 'portal.city', type: 'text', autocomplete: 'address-level2' },
    { name: 'zip', label: 'portal.zip', type: 'text', autocomplete: 'postal-code' },
  ];

  private readonly api = inject(PortalAccountApi);
  private readonly brandApi = inject(BrandApi);
  private readonly sessionStore = inject(SessionStore);
  private readonly router = inject(Router);
  private readonly queryClient = inject(QueryClient);
  private readonly errorReporter = inject(ErrorReporter);
  protected readonly brand = injectQuery(() => this.brandApi.brandQuery());
  protected readonly account = injectQuery(() => this.api.detailsQuery());
  protected readonly userName = computed(() => this.sessionStore.user()?.name ?? '');
  protected readonly draft = signal<PortalDetails | null>(null);
  protected readonly saving = signal(false);
  protected readonly saved = signal(false);
  protected readonly errorMessage = signal<string | null>(null);
  protected readonly countries = computed(() => this.account.data()?.countries ?? []);

  constructor() {
    effect(() => {
      const details = this.account.data()?.details;
      if (details && this.draft() === null) {
        this.draft.set({ ...details });
      }
    });
  }

  protected text(field: TextField): string {
    const value = this.draft()?.[field];
    return typeof value === 'string' ? value : '';
  }

  protected change(field: TextField, event: Event): void {
    const value = event.target instanceof HTMLInputElement ? event.target.value : '';
    this.draft.update((draft) => (draft ? { ...draft, [field]: value } : draft));
    this.saved.set(false);
  }

  protected changeCountry(event: Event): void {
    const id = event.target instanceof HTMLSelectElement ? Number(event.target.value) : 0;
    this.draft.update((draft) => (draft ? { ...draft, country_id: id > 0 ? id : false } : draft));
    this.saved.set(false);
  }

  protected async save(event: Event): Promise<void> {
    event.preventDefault();
    const draft = this.draft();
    if (!draft) {
      return;
    }
    this.saving.set(true);
    this.errorMessage.set(null);
    try {
      const data = await this.api.save(draft);
      this.queryClient.setQueryData(this.api.detailsQuery().queryKey, data);
      this.draft.set({ ...data.details });
      this.saved.set(true);
    } catch (error) {
      this.errorMessage.set(this.errorReporter.describe(error));
    } finally {
      this.saving.set(false);
    }
  }

  protected async signOut(): Promise<void> {
    await this.sessionStore.logout();
    await this.router.navigateByUrl('/login');
  }
}
