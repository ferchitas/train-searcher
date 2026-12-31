import { Component } from '@angular/core';
import { RouterOutlet } from '@angular/router';

/** Root shell of the application: hosts the routed feature pages. */
@Component({
  imports: [RouterOutlet],
  selector: 'app-root',
  styleUrl: './app.scss',
  templateUrl: './app.html',
})
export class App {}
