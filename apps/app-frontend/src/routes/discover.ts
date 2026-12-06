// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

import './meta'

import type { RouteRecordRaw } from 'vue-router'

/** Discover vertical: browse, favorites, and multi-provider project pages. */
export const discoverRoutes: RouteRecordRaw[] = [
    {
        path: '/resource/:id',
        name: 'ResourceProject',
        component: () => import('@/pages/project/ResourceRoute.vue'),
        meta: { requiresNetwork: true, useContext: true, pageTransitionGroup: 'project' },
    },
    {
        path: '/browse/favorites',
        name: 'Favorites',
        component: () => import('@/pages/Favorites.vue'),
        meta: {
            requiresNetwork: true,
            useContext: true,
            breadcrumb: [{ name: '?FavoritesTitle' }],
            discordActivity: 'Browsing favorites...',
            pageTransitionGroup: 'browse',
        },
    },
    {
        path: '/browse/schematic',
        name: 'DiscoverSchematics',
        component: () => import('@/pages/Schematics.vue'),
        meta: {
            requiresNetwork: true,
            useContext: true,
            breadcrumb: [{ name: '?BrowseTitle' }],
            pageTransitionGroup: 'browse',
        },
    },
    {
        path: '/browse/:projectType',
        name: 'DiscoverContent',
        component: () => import('@/pages/Browse.vue'),
        meta: {
            requiresNetwork: true,
            useContext: true,
            breadcrumb: [{ name: '?BrowseTitle' }],
            discordActivity: 'Browsing mods...',
            pageTransitionGroup: 'browse',
        },
    },
    {
        path: '/:projectType(mod|plugin|datapack|resourcepack|shader|modpack)/:id/:rest(.*)*',
        redirect: (to) => {
            const restParam = to.params.rest
            const restSegments = Array.isArray(restParam) ? restParam : restParam ? [restParam] : []
            const rest = restSegments.length ? `/${restSegments.join('/')}` : ''
            return `/project/${to.params.id}${rest}${to.hash}`
        },
    },
    {
        path: '/project/curseforge/:id',
        name: 'CurseForgeProject',
        component: () => import('@/pages/project/CurseForge.vue'),
        props: true,
        meta: {
            requiresNetwork: true,
            useContext: true,
            breadcrumb: [{ name: '?Project' }],
            discordActivity: 'Browsing mods...',
            pageTransitionGroup: 'curseforge-project',
        },
    },
    {
        path: '/project/curseforge/:id/versions',
        name: 'CurseForgeProjectVersions',
        component: () => import('@/pages/project/CurseForge.vue'),
        props: true,
        meta: {
            requiresNetwork: true,
            useContext: true,
            breadcrumb: [
                { name: '?Project', link: '/project/curseforge/{id}' },
                { name: 'Versions' },
            ],
            discordActivity: 'Browsing mods...',
            pageTransitionGroup: 'curseforge-project',
        },
    },
    {
        path: '/project/curseforge/:id/changelog',
        name: 'CurseForgeProjectChangelog',
        component: () => import('@/pages/project/CurseForge.vue'),
        props: true,
        meta: {
            requiresNetwork: true,
            useContext: true,
            pageTransitionGroup: 'curseforge-project',
        },
    },
    {
        path: '/project/curseforge/:id/gallery',
        name: 'CurseForgeProjectGallery',
        component: () => import('@/pages/project/CurseForge.vue'),
        props: true,
        meta: {
            requiresNetwork: true,
            useContext: true,
            breadcrumb: [
                { name: '?Project', link: '/project/curseforge/{id}' },
                { name: 'Gallery' },
            ],
            discordActivity: 'Browsing mods...',
            pageTransitionGroup: 'curseforge-project',
        },
    },
    {
        path: '/project/mcarchive/:slug',
        name: 'McArchiveProject',
        component: () => import('@/pages/project/McArchive.vue'),
        props: true,
        meta: {
            requiresNetwork: true,
            useContext: true,
            breadcrumb: [{ name: '?Project' }],
            discordActivity: 'Browsing mods...',
            pageTransitionGroup: 'mcarchive-project',
        },
    },
    {
        path: '/project/planet-minecraft/:id',
        name: 'PlanetMinecraftProject',
        component: () => import('@/pages/project/PlanetMinecraft.vue'),
        props: true,
        meta: {
            requiresNetwork: true,
            useContext: true,
            breadcrumb: [{ name: '?Project' }],
            discordActivity: 'Browsing mods...',
            pageTransitionGroup: 'planet-minecraft-project',
        },
    },
    {
        path: '/project/:source(shimu|reden|buildschematics)/:id/:tab(files)?',
        name: 'SchematicProject',
        component: () => import('@/pages/project/Schematic.vue'),
        meta: {
            requiresNetwork: true,
            useContext: true,
            breadcrumb: [{ name: '?Project' }],
            pageTransitionGroup: 'shimu-project',
        },
    },
    {
        path: '/project/:id',
        name: 'Project',
        component: () => import('@/pages/project/Index.vue'),
        props: true,
        meta: {
            requiresNetwork: true,
            discordActivity: 'Browsing mods...',
            pageTransitionGroup: 'project',
        },
        children: [
            {
                path: '',
                name: 'Description',
                component: () => import('@/pages/project/Description.vue'),
                meta: {
                    requiresNetwork: true,
                    useContext: true,
                    breadcrumb: [{ name: '?Project' }],
                },
            },
            {
                path: 'versions',
                name: 'Versions',
                component: () => import('@/pages/project/Versions.vue'),
                meta: {
                    requiresNetwork: true,
                    useContext: true,
                    breadcrumb: [
                        { name: '?Project', link: '/project/{id}/' },
                        { name: 'Versions' },
                    ],
                },
            },
            {
                path: 'version/:version',
                name: 'Version',
                component: () => import('@/pages/project/Version.vue'),
                props: true,
                meta: {
                    requiresNetwork: true,
                    useContext: true,
                    breadcrumb: [
                        { name: '?Project', link: '/project/{id}/' },
                        { name: 'Versions', link: '/project/{id}/versions' },
                        { name: '?Version' },
                    ],
                },
            },
            {
                path: 'changelog',
                name: 'Changelog',
                component: () => import('@/pages/project/Changelog.vue'),
                meta: { requiresNetwork: true, useContext: true },
            },
            {
                path: 'gallery',
                name: 'Gallery',
                component: () => import('@/pages/project/Gallery.vue'),
                meta: {
                    requiresNetwork: true,
                    useContext: true,
                    breadcrumb: [{ name: '?Project', link: '/project/{id}/' }, { name: 'Gallery' }],
                },
            },
        ],
    },
]
