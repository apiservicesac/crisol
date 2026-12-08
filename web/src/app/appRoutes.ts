import { inject } from '@angular/core';
import type { Routes } from '@angular/router';
import { DeveloperModeStore } from './core/preferences/developerModeStore';
import { sessionGuard } from './core/session/sessionGuard';
import { HomePage } from './pages/home/homePage';
import { LoginPage } from './pages/login/loginPage';
import { NotFoundPage } from './pages/notFound/notFoundPage';
import { ResetPasswordPage } from './pages/resetPassword/resetPasswordPage';
import { actionStackMatcher } from './core/router/actionStackMatcher';
import { unsavedChangesGuard } from './views/form/host/unsavedChangesGuard';

export const appRoutes: Routes = [
  { path: 'login', component: LoginPage, title: 'login.title' },
  { path: '', pathMatch: 'full', redirectTo: 'crisol' },
  { path: 'crisol', pathMatch: 'full', component: HomePage, canActivate: [sessionGuard], title: '' },
  // Developer mode only; otherwise the URL is not found, as an unknown action path.
  {
    path: 'crisol/design-catalog',
    loadComponent: () => import('./pages/designCatalog/designCatalogPage').then((module) => module.DesignCatalogPage),
    canMatch: [() => inject(DeveloperModeStore).enabled()],
    canActivate: [sessionGuard],
    title: 'designCatalog.title',
  },
  { path: 'reset-password', component: ResetPasswordPage, title: 'signup.resetTitle' },
  {
    matcher: actionStackMatcher,
    loadComponent: () => import('./pages/actionStack/actionStackPage').then((module) => module.ActionStackPage),
    canActivate: [sessionGuard],
    canDeactivate: [unsavedChangesGuard],
  },
  { path: '**', component: NotFoundPage, title: 'notFound.title' },
];
