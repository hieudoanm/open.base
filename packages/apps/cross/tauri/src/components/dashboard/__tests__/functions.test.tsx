import type { OpenBase } from '@open-base/sdk';
import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import FunctionsTab from '../FunctionsTab';
import { makeOpenBaseStub, type OpenBaseStub } from './stub';

const holder = vi.hoisted(() => ({ bz: null as unknown as OpenBase }));

vi.mock('@/lib/open-base', () => ({
  getOpenBase: () => holder.bz,
}));

let stub: OpenBaseStub;

beforeEach(() => {
  stub = makeOpenBaseStub();
  holder.bz = stub.raw as unknown as OpenBase;
});

describe('FunctionsTab', () => {
  it('creates or updates a function', async () => {
    render(<FunctionsTab />);
    fireEvent.click(await screen.findByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(stub.raw.functions.upsertWithOptions).toHaveBeenCalled()
    );
    expect(stub.raw.functions.upsertWithOptions.mock.calls[0][0]).toBe('hello');
  });

  it('invokes a function with JSON input', async () => {
    render(<FunctionsTab />);
    fireEvent.click(await screen.findByRole('button', { name: 'Run' }));
    await waitFor(() =>
      expect(stub.raw.functions.invoke).toHaveBeenCalledWith('hello', {
        name: 'OpenBase',
      })
    );
    expect(await screen.findByText(/"ok": true/)).toBeTruthy();
  });
});
