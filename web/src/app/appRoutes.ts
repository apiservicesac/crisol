import { inject } from '@angular/core';
import type { Routes } from '@angular/router';
import { DeveloperModeStore } from './core/preferences/developerModeStore';
import { internalUserGuard } from './core/session/internalUserGuard';
import { sessionGuard } from './core/session/sessionGuard';
import { LoginPage } from './pages/login/loginPage';
import { SignupPage } from './pages/signup/signupPage';
import { NotFoundPage } from './pages/notFound/notFoundPage';
import { ResetPasswordPage } from './pages/resetPassword/resetPasswordPage';
import { actionStackMatcher } from './core/router/actionStackMatcher';
import { FlaggedRoutePreloading } from './core/router/flaggedRoutePreloading';
import { unsavedChangesGuard } from './views/form/host/unsavedChangesGuard';

export const appRoutes: Routes = [
  { path: 'login', component: LoginPage, title: 'login.title' },
  { path: '', pathMatch: 'full', redirectTo: 'crisol' },
  {
    path: 'crisol/design-catalog',
    loadComponent: () => import('./pages/designCatalog/designCatalogPage').then((module) => module.DesignCatalogPage),
    canMatch: [() => inject(DeveloperModeStore).enabled()],
    canActivate: [sessionGuard],
    title: 'designCatalog.title',
  },
  { path: 'reset-password', component: ResetPasswordPage, title: 'signup.resetTitle' },
  { path: 'signup', component: SignupPage, title: 'signup.createTitle' },
  {
    matcher: actionStackMatcher,
    loadComponent: () => import('./pages/actionStack/actionStackPage').then((module) => module.ActionStackPage),
    data: FlaggedRoutePreloading.data,
    canActivate: [internalUserGuard],
    canDeactivate: [unsavedChangesGuard],
  },
  { path: '**', component: NotFoundPage, title: 'notFound.title' },
];
