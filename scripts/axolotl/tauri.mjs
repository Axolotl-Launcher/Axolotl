// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { runWithBuildJobs } from './build-jobs.mjs'
import { app } from './desktop-build-utils.mjs'

runWithBuildJobs('pnpm', ['exec', 'tauri', ...process.argv.slice(2)], { cwd: app })
