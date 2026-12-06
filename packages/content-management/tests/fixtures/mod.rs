// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Public API projections captured on 2026-10-11 from official MR v2 and CF v1.
//! Only public metadata is retained; headers, credentials, authors, and prose are omitted.

pub const MR_IRIS: &str = r#"{
  "id": "G5dd9TM4",
  "project_id": "YL57xq9U",
  "version_number": "1.7.1+1.20.1",
  "date_published": "2024-06-13T21:16:01.660652Z",
  "version_type": "release",
  "dependencies": [],
  "game_versions": [
    "1.20.1"
  ],
  "loaders": [
    "fabric",
    "quilt"
  ],
  "files": [
    {
      "id": "5w1tx5at",
      "hashes": {
        "sha1": "574992b5760f3bf2f9aa0b70984f19fb1952b748",
        "sha512": "e0b8fe9adbecb427b00d4e90a21dc2730ed18415f9037ecfe4904ca9d246c1cc04cf8799ae0abf62d660bfde5faeec578afe7d4c0cb2c67045ce1ef2d45eea4c"
      },
      "url": "https://cdn.modrinth.com/data/YL57xq9U/versions/G5dd9TM4/iris-1.7.1%2Bmc1.20.1.jar",
      "filename": "iris-1.7.1+mc1.20.1.jar",
      "primary": true,
      "size": 2684113,
      "file_type": null
    }
  ]
}"#;

pub const CF_IRIS: &str = r#"{
  "id": 5425378,
  "modId": 455508,
  "fileName": "iris-1.7.1+mc1.20.1.jar",
  "fileDate": "2024-06-13T21:19:09.203Z",
  "fileLength": 2684113,
  "releaseType": 1,
  "hashes": [
    {
      "value": "574992b5760f3bf2f9aa0b70984f19fb1952b748",
      "algo": 1
    },
    {
      "value": "aec4a86587848b38ef10969455af58d9",
      "algo": 2
    }
  ],
  "gameVersions": [
    "Fabric",
    "Client",
    "1.20.1",
    "Quilt"
  ],
  "dependencies": [
    {
      "modId": 394468,
      "relationType": 3
    }
  ],
  "fileFingerprint": 1967997505,
  "downloadUrl": "https://edge.forgecdn.net/files/5425/378/iris-1.7.1%2bmc1.20.1.jar"
}"#;

pub const MR_BALM_43: &str = r#"{
  "id": "1VlYVa3k",
  "project_id": "MBAkmtvl",
  "version_number": "7.3.43+forge-1.20.1",
  "date_published": "2026-09-12T04:34:18.698358Z",
  "version_type": "release",
  "dependencies": [],
  "game_versions": [
    "1.20",
    "1.20.1"
  ],
  "loaders": [
    "forge"
  ],
  "files": [
    {
      "id": "zGCGLnvI",
      "hashes": {
        "sha1": "4248e3b8fb20e9b6432d2225325c605f4ad7b211",
        "sha512": "9f768f35b0e56e1aaaa0b9f690c3490e52e3ba54bf5f529742c07f93f991a4cdb6879b3630382684ebb75b8195fe1ac89d70c45d7d9397b096f014172c0f3901"
      },
      "url": "https://cdn.modrinth.com/data/MBAkmtvl/versions/1VlYVa3k/balm-forge-1.20.1-7.3.43.jar",
      "filename": "balm-forge-1.20.1-7.3.43.jar",
      "primary": true,
      "size": 561741,
      "file_type": null
    }
  ]
}"#;

pub const CF_BALM_43: &str = r#"{
  "id": 8862257,
  "modId": 531761,
  "fileName": "balm-forge-1.20.1-7.3.43.jar",
  "fileDate": "2026-09-12T04:42:28.667Z",
  "fileLength": 561741,
  "releaseType": 1,
  "hashes": [
    {
      "value": "4248e3b8fb20e9b6432d2225325c605f4ad7b211",
      "algo": 1
    },
    {
      "value": "ffb13f58ff48a7dc2a3d1ffc13ca3573",
      "algo": 2
    }
  ],
  "gameVersions": [
    "Client",
    "1.20.1",
    "Forge",
    "1.20",
    "Server"
  ],
  "dependencies": [],
  "fileFingerprint": 2738453620,
  "downloadUrl": "https://edge.forgecdn.net/files/8862/257/balm-forge-1.20.1-7.3.43.jar"
}"#;

pub const MR_BALM_44: &str = r#"{
  "id": "dDN38ae7",
  "project_id": "MBAkmtvl",
  "version_number": "7.3.44+forge-1.20.1",
  "date_published": "2026-09-25T05:55:37.282932Z",
  "version_type": "release",
  "dependencies": [],
  "game_versions": [
    "1.20",
    "1.20.1"
  ],
  "loaders": [
    "forge"
  ],
  "files": [
    {
      "id": "6xq1cB3N",
      "hashes": {
        "sha512": "bdabc656c7f60d6476a7d8c3d1f7a3d174854c9c4a466a9ff9b220737b717bc8069229471f7cf7eac574ba15e1263b76da8fef2ed1a5273d53e1c9cbf041ad9b",
        "sha1": "dae7e647fc54609e66e4f910931be65776352b72"
      },
      "url": "https://cdn.modrinth.com/data/MBAkmtvl/versions/dDN38ae7/balm-forge-1.20.1-7.3.44.jar",
      "filename": "balm-forge-1.20.1-7.3.44.jar",
      "primary": true,
      "size": 561741,
      "file_type": null
    }
  ]
}"#;

pub const CF_BALM_44: &str = r#"{
  "id": 8969708,
  "modId": 531761,
  "fileName": "balm-forge-1.20.1-7.3.44.jar",
  "fileDate": "2026-09-25T05:55:43.953Z",
  "fileLength": 561741,
  "releaseType": 1,
  "hashes": [
    {
      "value": "b3f8a6a5823d3b4f2dce19c8aea9373e24bcb443",
      "algo": 1
    },
    {
      "value": "1f438ba183dbe403336c8bef9445ce31",
      "algo": 2
    }
  ],
  "gameVersions": [
    "Client",
    "1.20.1",
    "Forge",
    "1.20",
    "Server"
  ],
  "dependencies": [],
  "fileFingerprint": 2952331296,
  "downloadUrl": "https://edge.forgecdn.net/files/8969/708/balm-forge-1.20.1-7.3.44.jar"
}"#;

pub const MR_SEARCH: &str = r#"{
  "hits": [
    {
      "project_id": "aT8BzaOj",
      "slug": "itemphysic",
      "title": "ItemPhysic",
      "project_type": "mod"
    },
    {
      "project_id": "OuyCgP8t",
      "slug": "itemphysic-lite",
      "title": "ItemPhysic Lite",
      "project_type": "mod"
    },
    {
      "project_id": "BngtDh26",
      "slug": "itemphysicliteconfig",
      "title": "ItemPhysic Lite Config",
      "project_type": "mod"
    },
    {
      "project_id": "AmdUYnPp",
      "slug": "itemphysic-1.7.10-unofficial",
      "title": "ItemPhysic Legacy Unofficial",
      "project_type": "mod"
    },
    {
      "project_id": "P5jUo1gr",
      "slug": "itemphysicguns",
      "title": "ItemPhysic Guns",
      "project_type": "mod"
    },
    {
      "project_id": "lVXzpNk4",
      "slug": "itemphysic3d-items-vanillaism",
      "title": "[ItemPhysic]3D Items-Vanillaism",
      "project_type": "resourcepack"
    },
    {
      "project_id": "Eb3FjNlk",
      "slug": "itemphysics-fire-starter-add-on",
      "title": "ItemPhysics - Fire Starter Add on",
      "project_type": "mod"
    },
    {
      "project_id": "Byppp4dt",
      "slug": "nv-itemphysics",
      "title": "NightVisuals ItemPhysics",
      "project_type": "mod"
    },
    {
      "project_id": "eB7wWXRE",
      "slug": "kubejs-itemphysics",
      "title": "KubeJS ItemPhysics",
      "project_type": "mod"
    }
  ]
}"#;

pub const CF_SEARCH: &str = r#"{
  "data": [
    {
      "id": 1688914,
      "slug": "itemphysic-fixes",
      "name": "ItemPhysic Fixes"
    },
    {
      "id": 1602236,
      "slug": "nightvisuals-itemphysics",
      "name": "NightVisuals ItemPhysics"
    },
    {
      "id": 1205549,
      "slug": "kubejs-itemphysics",
      "name": "KubeJS ItemPhysics"
    },
    {
      "id": 1113039,
      "slug": "itemphysic-1-7-10-unofficial",
      "name": "ItemPhysic Legacy Unofficial"
    },
    {
      "id": 1609551,
      "slug": "itemphysics-fire-starter-add-on",
      "name": "ItemPhysics - Fire Starter Add on"
    },
    {
      "id": 1451825,
      "slug": "itemphysic-guns",
      "name": "ItemPhysic Guns"
    },
    {
      "id": 480543,
      "slug": "itemphysic-lite-fabric",
      "name": "ItemPhysic Lite - Fabric"
    },
    {
      "id": 270441,
      "slug": "itemphysic-lite",
      "name": "ItemPhysic Lite"
    },
    {
      "id": 258587,
      "slug": "itemphysic",
      "name": "ItemPhysic Full"
    }
  ]
}"#;
