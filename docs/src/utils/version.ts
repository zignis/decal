import workspaceManifest from '../../../Cargo.toml?raw';

/** crate version from workspace manifest */
export const version = workspaceManifest.match(/^version = "(.+)"/m)?.[1];
