import { expect } from 'vitest'

expect.extend({
  toBeDisabled(element: HTMLButtonElement) {
    return { pass: element.disabled, message: () => `expected ${element.outerHTML} to be disabled` }
  },
})

declare module 'vitest' {
  interface Assertion {
    toBeDisabled(): void
  }
}
