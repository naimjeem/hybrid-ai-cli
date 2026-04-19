import test from 'node:test';
import assert from 'node:assert/strict';
import { getCloudProvider } from '../src/cloudHandler.js';

test('getCloudProvider maps Claude models to Anthropic', () => {
  assert.equal(getCloudProvider('claude-3-5-sonnet-latest'), 'anthropic');
});

test('getCloudProvider maps Gemini models to Google', () => {
  assert.equal(getCloudProvider('gemini-2.5-pro'), 'gemini');
});

test('getCloudProvider maps GLM models to Zhipu', () => {
  assert.equal(getCloudProvider('glm-4'), 'glm');
});

test('getCloudProvider defaults unknown models to OpenAI', () => {
  assert.equal(getCloudProvider('gpt-4o'), 'openai');
  assert.equal(getCloudProvider('o3-mini'), 'openai');
});
