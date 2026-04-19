import { runCloudModel } from './cloudHandler.js';
import { runLocalModel } from './localHandler.js';
import { determineIntent, type IntendedTarget } from './router.js';

export type HybridRequestOptions = {
  cloudModel: string;
  localModel: string;
};

export type HybridRequestResult = {
  intent: IntendedTarget;
  response: string;
};

export async function executeHybridRequest(
  prompt: string,
  options: HybridRequestOptions,
): Promise<HybridRequestResult> {
  const intent = await determineIntent(prompt, options.localModel);
  const response = intent === 'LOCAL'
    ? await runLocalModel(prompt, options.localModel)
    : await runCloudModel(prompt, options.cloudModel);

  return {
    intent,
    response,
  };
}
