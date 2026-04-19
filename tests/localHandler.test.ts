import test from 'node:test';
import assert from 'node:assert/strict';
import { runLocalModel } from '../src/localHandler.js';

test('runLocalModel sends the prompt to the injected Ollama client', async () => {
  const calls: Array<{
    model: string;
    messages: Array<{ role: string; content: string }>;
  }> = [];

  const client = {
    async chat(request: {
      model: string;
      messages: Array<{ role: string; content: string }>;
    }) {
      calls.push(request);
      return {
        message: {
          content: 'local response',
        },
      };
    },
  };

  const response = await runLocalModel('Ping', 'llama3.2', client);

  assert.equal(response, 'local response');
  assert.deepEqual(calls, [
    {
      model: 'llama3.2',
      messages: [{ role: 'user', content: 'Ping' }],
    },
  ]);
});
