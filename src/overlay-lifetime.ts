/** Invalidates asynchronous window work when the overlay is hidden or replaced. */
export class OverlayLifetime {
  private revision = 0;
  private visible = false;
  open() { this.visible = true; return ++this.revision; }
  close() { this.visible = false; ++this.revision; }
  ticket() { return this.revision; }
  current(ticket: number) { return this.visible && ticket === this.revision; }
}
