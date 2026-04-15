#!/usr/bin/env node

import { Command } from 'commander';
import { input } from '@inquirer/prompts';
import chalk from 'chalk';
import ora from 'ora';
import * as dotenv from 'dotenv';
import { determineIntent } from './router.js';
import { runLocalModel } from './localHandler.js';
import { runCloudModel } from './cloudHandler.js';

// Load env vars
dotenv.config();

const program = new Command();

program
  .name('hyai')
  .description('Hybrid AI CLI Tool - Intelligently routes queries to local or cloud models')
  .version('1.0.0');

program
  .command('chat')
  .description('Start an interactive chat session')
  .option('-l, --local-model <model>', 'Local model to use (default: llama3.2)', 'llama3.2')
  .option('-c, --cloud-model <model>', 'Cloud model to use (default: gpt-4o)', 'gpt-4o')
  .action(async (options) => {
    console.log(chalk.cyan.bold('Welcome to the Hybrid AI CLI!'));
    console.log(chalk.gray(`Local Model: ${options.localModel} | Cloud Model: ${options.cloudModel}`));
    console.log(chalk.gray('Type "exit" or "quit" to stop.'));
    console.log('');

    while (true) {
      const userPrompt = await input({ message: chalk.bold('You:') });
      if (userPrompt.toLowerCase() === 'exit' || userPrompt.toLowerCase() === 'quit') {
        break;
      }
      if (!userPrompt.trim()) continue;

      const routingSpinner = ora('Routing query...').start();
      
      try {
        const intent = await determineIntent(userPrompt, options.localModel);
        routingSpinner.succeed(`Routed to: ${intent === 'LOCAL' ? chalk.green('LOCAL') : chalk.blue('CLOUD')}`);

        const requestSpinner = ora(`Generating response via ${intent}...`).start();
        let response = '';
        
        try {
          if (intent === 'LOCAL') {
            response = await runLocalModel(userPrompt, options.localModel);
          } else {
            response = await runCloudModel(userPrompt, options.cloudModel);
          }
          requestSpinner.stop();
          console.log(`\n${chalk.magenta('AI:')} ${response}\n`);
        } catch (execError: any) {
          requestSpinner.fail('Failed to process request.');
          console.error(chalk.red(execError.message));
        }

      } catch (err: any) {
        routingSpinner.fail('Routing failed.');
        console.error(chalk.red(err.message));
      }
    }
  });

program
  .command('ask <query>')
  .description('Ask a single question and get routed response')
  .option('-l, --local-model <model>', 'Local model to use (default: llama3.2)', 'llama3.2')
  .option('-c, --cloud-model <model>', 'Cloud model to use (default: gpt-4o)', 'gpt-4o')
  .action(async (query, options) => {
    const routingSpinner = ora('Routing query...').start();
      
    try {
      const intent = await determineIntent(query, options.localModel);
      routingSpinner.succeed(`Routed to: ${intent === 'LOCAL' ? chalk.green('LOCAL') : chalk.blue('CLOUD')}`);

      const requestSpinner = ora(`Generating response via ${intent}...`).start();
      let response = '';
      
      try {
        if (intent === 'LOCAL') {
          response = await runLocalModel(query, options.localModel);
        } else {
          response = await runCloudModel(query, options.cloudModel);
        }
        requestSpinner.stop();
        console.log(`\n${chalk.magenta('AI:')} ${response}\n`);
      } catch (execError: any) {
        requestSpinner.fail('Failed to process request.');
        console.error(chalk.red(execError.message));
      }

    } catch (err: any) {
      routingSpinner.fail('Routing failed.');
      console.error(chalk.red(err.message));
    }
  });

program.parse(process.argv);
