import { ComponentTesting } from '../../../testing/componentTesting';
import { PasswordInput } from './passwordInput';

describe('PasswordInput', () => {
  beforeEach(() => {
    ComponentTesting.configure();
  });

  it('ignores the plain key events of a browser autofill', async () => {
    const testing = ComponentTesting.create(PasswordInput, { inputId: 'password' });
    await testing.settle();
    const field = testing.query('#password');
    expect(() => {
      field?.dispatchEvent(new Event('keydown'));
      field?.dispatchEvent(new Event('keyup'));
    }).not.toThrow();
  });

  it('shows the caps lock hint from a real key event', async () => {
    const testing = ComponentTesting.create(PasswordInput, { inputId: 'password' });
    await testing.settle();
    const keydown = new KeyboardEvent('keydown', { key: 'A', modifierCapsLock: true });
    testing.query('#password')?.dispatchEvent(keydown);
    await testing.settle();
    expect(testing.query('[role=status]')).not.toBeNull();
  });
});
