import { Routes } from '@angular/router';

import { authGuard } from './core/auth/auth.guard';

export const routes: Routes = [
  {
    path: 'login',
    title: 'Entrar · Train Searcher',
    loadComponent: () => import('./features/login/login.page').then((m) => m.LoginPage),
  },
  // US1+ add their pages as children of this protected shell.
  { path: '', canActivate: [authGuard], children: [] },
  { path: '**', redirectTo: '' },
];
