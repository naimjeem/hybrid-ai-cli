#!/usr/bin/env node

import { Command } from 'commander';
import chalk from 'chalk';
import ora from 'ora';
import * as dotenv from 'dotenv';
import { executeHybridRequest } from './app.js';
import { startChatTui } from './tui.js';

// Load env vars
dotenv.config();

const program = new Command();

program
  .name('hyai')
  .description('Hybrid AI CLI Tool - Intelligently routes queries to local or cloud models')
  .version('1.0.0');

program
  .command('chat')
  .description('Start the interactive TUI chat session')
  .option('-l, --local-model <model>', 'Local model to use (default: llama3.2)', 'llama3.2')
  .option('-c, --cloud-model <model>', 'Cloud model to use (default: gpt-4o)', 'gpt-4o')
  .action(async (options) => {
    await startChatTui({
      cloudModel: options.cloudModel,
      localModel: options.localModel,
    });
  });

program
  .command('ask <query>')
  .description('Ask a single question and get routed response')
  .option('-l, --local-model <model>', 'Local model to use (default: llama3.2)', 'llama3.2')
  .option('-c, --cloud-model <model>', 'Cloud model to use (default: gpt-4o)', 'gpt-4o')
  .action(async (query, options) => {
    const routingSpinner = ora('Routing query...').start();
      
    try {
      const result = await executeHybridRequest(query, {
        cloudModel: options.cloudModel,
        localModel: options.localModel,
      });
      routingSpinner.succeed(`Routed to: ${result.intent === 'LOCAL' ? chalk.green('LOCAL') : chalk.blue('CLOUD')}`);
      console.log(`\n${chalk.magenta('AI:')} ${result.response}\n`);

    } catch (err: any) {
      routingSpinner.fail('Routing failed.');
      console.error(chalk.red(err.message));
    }
  });

program.parse(process.argv);
