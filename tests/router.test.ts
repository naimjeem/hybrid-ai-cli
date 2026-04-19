import test from 'node:test';
import assert from 'node:assert/strict';
import { buildRouterPrompt, determineIntent, parseRouterOutput } from '../src/router.js';

test('buildRouterPrompt embeds the original user prompt', () => {
  const prompt = 'Summarize this article';
  const routerPrompt = buildRouterPrompt(prompt);

  assert.match(routerPrompt, /Output exactly one word: "LOCAL" or "CLOUD"/);
  assert.match(routerPrompt, /User Prompt: "Summarize this article"/);
});

test('parseRouterOutput returns CLOUD when model response includes CLOUD', () => {
  assert.equal(parseRouterOutput(' cloud '), 'CLOUD');
  assert.equal(parseRouterOutput('Route to cloud'), 'CLOUD');
});

test('parseRouterOutput defaults to LOCAL for non-CLOUD responses', () => {
  assert.equal(parseRouterOutput('LOCAL'), 'LOCAL');
  assert.equal(parseRouterOutput('something unexpected'), 'LOCAL');
});

test('determineIntent sends the prompt to the configured local model', async () => {
  const calls: Array<{
    model: string;
    messages: Array<{ role: string; content: string }>;
    options?: { temperature?: number };
  }> = [];

  const client = {
    async chat(request: {
      model: string;
      messages: Array<{ role: string; content: string }>;
      options?: { temperature?: number };
    }) {
      calls.push(request);
      return {
        message: {
          content: 'LOCAL',
        },
      };
    },
  };

  const target = await determineIntent('Draft a short thank-you note', 'phi3', client);

  assert.equal(target, 'LOCAL');
  assert.equal(calls.length, 1);
  assert.equal(calls[0]?.model, 'phi3');
  assert.equal(calls[0]?.options?.temperature, 0.1);
  assert.match(calls[0]?.messages[0]?.content ?? '', /Draft a short thank-you note/);
});

test('determineIntent falls back to CLOUD when the router call fails', async () => {
  const client = {
    async chat() {
      throw new Error('Ollama unavailable');
    },
  };

  const target = await determineIntent('Solve this proof', 'llama3.2', client);

  assert.equal(target, 'CLOUD');
});
