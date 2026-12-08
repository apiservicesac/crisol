import { Injectable, inject } from '@angular/core';
import { queryOptions } from '@tanstack/angular-query';
import { ApiClient } from './apiClient';
import type { CompanyBrand } from './types/companyBrand';

/** The company's brand on the sign-in pages, read without a session (the `web` module's public route). */
@Injectable({ providedIn: 'root' })
export class BrandApi {
  private readonly client = inject(ApiClient);

  brandQuery() {
    return queryOptions({
      queryKey: ['companyBrand'] as const,
      queryFn: () => this.client.get<CompanyBrand>('/web/company_brand'),
      staleTime: 5 * 60_000,
      retry: false,
      meta: { errorDisplay: 'silent' },
    });
  }
}
