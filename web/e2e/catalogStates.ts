import type { CDPSession, Page } from '@playwright/test';

/**
 * Forces the pointer and focus states the design catalog labels (`data-catalog-state`) on the first control of each
 * specimen, through Chromium's DevTools protocol, so the screenshots show them without moving the pointer.
 */
export class CatalogStates {
  private static readonly pseudoClasses: Record<string, string[]> = {
    hover: ['hover'],
    focus: ['focus', 'focus-visible', 'focus-within'],
    active: ['hover', 'active'],
  };

  private constructor(private readonly session: CDPSession) {}

  static async force(page: Page): Promise<void> {
    const states = new CatalogStates(await page.context().newCDPSession(page));
    await states.forceAll();
  }

  private async forceAll(): Promise<void> {
    await this.session.send('DOM.enable');
    await this.session.send('CSS.enable');
    const document = await this.session.send('DOM.getDocument', { depth: -1 });
    const specimens = await this.session.send('DOM.querySelectorAll', {
      nodeId: document.root.nodeId,
      selector: '[data-catalog-state]',
    });
    for (const specimen of specimens.nodeIds) {
      await this.forceOn(specimen);
    }
  }

  private async forceOn(specimen: number): Promise<void> {
    const attributes = (await this.session.send('DOM.getAttributes', { nodeId: specimen })).attributes;
    const state = attributes[attributes.indexOf('data-catalog-state') + 1] ?? '';
    const forced = CatalogStates.pseudoClasses[state] ?? [];
    const control = await this.session.send('DOM.querySelector', {
      nodeId: specimen,
      selector: 'button, input, select, textarea, a',
    });
    if (control.nodeId !== 0) {
      await this.session.send('CSS.forcePseudoState', { nodeId: control.nodeId, forcedPseudoClasses: forced });
    }
    const wrapper = await this.session.send('DOM.querySelector', { nodeId: specimen, selector: 'label' });
    if (wrapper.nodeId !== 0 && state === 'focus') {
      await this.session.send('CSS.forcePseudoState', {
        nodeId: wrapper.nodeId,
        forcedPseudoClasses: ['focus-within'],
      });
    }
  }
}
