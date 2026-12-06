// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import { runWithBuildJobs } from './build-jobs.mjs'

runWithBuildJobs('cargo', process.argv.slice(2), { cwd: process.cwd() })
