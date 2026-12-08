import { Component } from '@angular/core';

@Component({
  selector: 'app-placeholder-page',
  template: `
    <div class="rounded-lg border border-[hsl(var(--border))] bg-[hsl(var(--card))] p-6 shadow-sm">
      <h1 class="text-xl font-semibold">Modulo em construcao</h1>
      <p class="mt-2 text-sm text-[hsl(var(--muted-foreground))]">Esta tela sera implementada na proxima fase.</p>
    </div>
  `,
})
export class PlaceholderPage {}
