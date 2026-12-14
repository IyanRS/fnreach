//! Deterministic bottom-up derivation: name resolution, call graph, effect
//! propagation to a fixpoint, and roll-up of facts into modules.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::model::*;
use crate::scip;

/// Path prefix -> effect. Longest matching prefix wins; matching is per path
/// segment. Projects extend this with an `[effects]` table in `fnreach.toml`.
pub(crate) const RULES: &[(&str, &str)] = &[
    ("std::fs::read", "fs.read"),
    ("std::fs::read_to_string", "fs.read"),
    ("std::fs::read_dir", "fs.read"),
    ("std::fs::metadata", "fs.read"),
    ("std::fs::canonicalize", "fs.read"),
    ("std::fs::File::open", "fs.read"),
    ("std::fs::write", "fs.write"),
    ("std::fs::File::create", "fs.write"),
    ("std::fs::OpenOptions", "fs.write"),
    ("std::fs::create_dir", "fs.write"),
    ("std::fs::create_dir_all", "fs.write"),
    ("std::fs::remove_file", "fs.write"),
    ("std::fs::remove_dir", "fs.write"),
    ("std::fs::remove_dir_all", "fs.write"),
    ("std::fs::rename", "fs.write"),
    ("std::fs::copy", "fs.write"),
    ("std::fs::hard_link", "fs.write"),
    ("std::fs::soft_link", "fs.write"),
    ("std::fs::set_permissions", "fs.write"),
    ("std::fs::set_times", "fs.write"),
    ("std::fs::set_times_nofollow", "fs.write"),
    ("std::fs::File::set_len", "fs.write"),
    ("std::fs::File::metadata", "fs.read"),
    ("std::fs::File::set_permissions", "fs.write"),
    ("std::fs::File::set_times", "fs.write"),
    ("std::fs::File::set_modified", "fs.write"),
    // Asking the file system about a path.
    // A `PathBuf` is asked through the `Path` it derefs to.
    ("std::path::PathBuf::exists", "fs.read"),
    ("std::path::PathBuf::try_exists", "fs.read"),
    ("std::path::PathBuf::is_file", "fs.read"),
    ("std::path::PathBuf::is_dir", "fs.read"),
    ("std::path::PathBuf::is_symlink", "fs.read"),
    ("std::path::PathBuf::metadata", "fs.read"),
    ("std::path::PathBuf::symlink_metadata", "fs.read"),
    ("std::path::PathBuf::read_dir", "fs.read"),
    ("std::path::PathBuf::read_link", "fs.read"),
    ("std::path::PathBuf::canonicalize", "fs.read"),
    // A directory entry and what it says about the file; a `Metadata` already read asks nothing more.
    ("std::fs::ReadDir", "fs.read"),
    ("std::fs::DirEntry::metadata", "fs.read"),
    ("std::fs::DirEntry::file_type", "fs.read"),
    ("std::fs::DirEntry::path", ""),
    ("std::fs::DirEntry::file_name", ""),
    ("std::path::Path::exists", "fs.read"),
    ("std::path::Path::try_exists", "fs.read"),
    ("std::path::Path::is_file", "fs.read"),
    ("std::path::Path::is_dir", "fs.read"),
    ("std::path::Path::is_symlink", "fs.read"),
    ("std::path::Path::metadata", "fs.read"),
    ("std::path::Path::symlink_metadata", "fs.read"),
    ("std::path::Path::read_dir", "fs.read"),
    ("std::path::Path::read_link", "fs.read"),
    ("std::path::Path::canonicalize", "fs.read"),
    ("std::fs::symlink_metadata", "fs.read"),
    ("std::fs::read_link", "fs.read"),
    ("std::fs::exists", "fs.read"),
    // `Read` and `Write` on a file (`impl Write for File` and for `&File`).
    ("std::fs::File::write", "fs.write"),
    ("std::fs::File::write_all", "fs.write"),
    ("std::fs::File::write_fmt", "fs.write"),
    ("std::fs::File::flush", "fs.write"),
    ("std::fs::File::write_vectored", "fs.write"),
    ("std::fs::File::write_all_vectored", "fs.write"),
    ("std::fs::&File::write", "fs.write"),
    ("std::fs::&File::write_vectored", "fs.write"),
    ("std::fs::File::read", "fs.read"),
    ("std::fs::File::read_exact", "fs.read"),
    ("std::fs::File::read_to_end", "fs.read"),
    ("std::fs::File::read_to_string", "fs.read"),
    ("std::fs::File::read_vectored", "fs.read"),
    ("std::fs::&File::read", "fs.read"),
    ("std::fs::&File::read_vectored", "fs.read"),
    ("std::os::unix::fs::symlink", "fs.write"),
    ("std::os::windows::fs::symlink_file", "fs.write"),
    ("std::os::windows::fs::symlink_dir", "fs.write"),
    // The C library's calls by name (what `std` itself calls): a crate that calls them directly.
    // rustix wraps the same system calls as libc (`rustix::fs::rename` is rename(2)).
    ("rustix::fs::rename", "fs.write"),
    ("rustix::fs::renameat", "fs.write"),
    ("rustix::fs::renameat_with", "fs.write"),
    ("rustix::fs::unlink", "fs.write"),
    ("rustix::fs::unlinkat", "fs.write"),
    ("rustix::fs::remove_dir", "fs.write"),
    ("rustix::fs::mkdir", "fs.write"),
    ("rustix::fs::mkdirat", "fs.write"),
    ("rustix::fs::symlink", "fs.write"),
    ("rustix::fs::symlinkat", "fs.write"),
    ("rustix::fs::link", "fs.write"),
    ("rustix::fs::linkat", "fs.write"),
    ("rustix::fs::chmod", "fs.write"),
    ("rustix::fs::fchmod", "fs.write"),
    ("rustix::fs::chmodat", "fs.write"),
    ("rustix::fs::chown", "fs.write"),
    ("rustix::fs::fchown", "fs.write"),
    ("rustix::fs::chownat", "fs.write"),
    ("rustix::fs::ftruncate", "fs.write"),
    ("rustix::fs::fallocate", "fs.write"),
    ("rustix::fs::utimensat", "fs.write"),
    ("rustix::fs::futimens", "fs.write"),
    ("rustix::fs::setxattr", "fs.write"),
    ("rustix::fs::lsetxattr", "fs.write"),
    ("rustix::fs::fsetxattr", "fs.write"),
    ("rustix::fs::removexattr", "fs.write"),
    ("rustix::fs::lremovexattr", "fs.write"),
    ("rustix::fs::fremovexattr", "fs.write"),
    ("rustix::fs::mknodat", "fs.write"),
    ("rustix::fs::copy_file_range", "fs.write"),
    ("rustix::fs::memfd_create", "fs.write"),
    ("rustix::fs::stat", "fs.read"),
    ("rustix::fs::lstat", "fs.read"),
    ("rustix::fs::fstat", "fs.read"),
    ("rustix::fs::statat", "fs.read"),
    ("rustix::fs::statx", "fs.read"),
    ("rustix::fs::statfs", "fs.read"),
    ("rustix::fs::fstatfs", "fs.read"),
    ("rustix::fs::readlink", "fs.read"),
    ("rustix::fs::readlinkat", "fs.read"),
    ("rustix::fs::access", "fs.read"),
    ("rustix::fs::accessat", "fs.read"),
    ("rustix::fs::getxattr", "fs.read"),
    ("rustix::fs::lgetxattr", "fs.read"),
    ("rustix::fs::fgetxattr", "fs.read"),
    ("rustix::fs::listxattr", "fs.read"),
    ("rustix::fs::llistxattr", "fs.read"),
    ("rustix::fs::flistxattr", "fs.read"),
    ("rustix::fs::Dir", "fs.read"),
    ("rustix::fs::open", "fs.read"),
    ("rustix::fs::openat", "fs.read"),
    ("rustix::net", "net"),
    ("rustix::process::kill_process", "process"),
    ("rustix::process::kill_process_group", "process"),
    ("rustix::process::kill_current_process_group", "process"),
    // libgit2, through its bindings: what the C library does is not read. A `*` matches the
    // rest of the name. Lookups read the repository on disk, and clone and fetch write it.
    ("libgit2_sys::git_repository_open*", "fs.read"),
    ("libgit2_sys::git_repository_discover", "fs.read"),
    ("libgit2_sys::git_repository_index", "fs.read"),
    ("libgit2_sys::git_repository_config*", "fs.read"),
    ("libgit2_sys::git_repository_head*", "fs.read"),
    ("libgit2_sys::git_repository_state", "fs.read"),
    ("libgit2_sys::git_repository_is_empty", "fs.read"),
    ("libgit2_sys::git_repository_message", "fs.read"),
    ("libgit2_sys::git_repository_mergehead_foreach", "fs.read"),
    ("libgit2_sys::git_repository_fetchhead_foreach", "fs.read"),
    ("libgit2_sys::git_repository_odb", "fs.read"),
    ("libgit2_sys::git_index_open", "fs.read"),
    ("libgit2_sys::git_index_read*", "fs.read"),
    ("libgit2_sys::git_status_list_new", "fs.read"),
    ("libgit2_sys::git_status_file", "fs.read"),
    ("libgit2_sys::git_status_foreach*", "fs.read"),
    ("libgit2_sys::git_status_should_ignore", "fs.read"),
    ("libgit2_sys::git_diff_index_to_workdir", "fs.read"),
    ("libgit2_sys::git_diff_tree_to_workdir*", "fs.read"),
    ("libgit2_sys::git_diff_tree_to_tree", "fs.read"),
    ("libgit2_sys::git_diff_tree_to_index", "fs.read"),
    ("libgit2_sys::git_diff_index_to_index", "fs.read"),
    ("libgit2_sys::git_object_lookup*", "fs.read"),
    ("libgit2_sys::git_commit_lookup*", "fs.read"),
    ("libgit2_sys::git_tree_lookup*", "fs.read"),
    ("libgit2_sys::git_blob_lookup*", "fs.read"),
    ("libgit2_sys::git_tag_lookup*", "fs.read"),
    ("libgit2_sys::git_reference_lookup", "fs.read"),
    ("libgit2_sys::git_reference_dwim", "fs.read"),
    ("libgit2_sys::git_reference_name_to_id", "fs.read"),
    ("libgit2_sys::git_reference_iterator*", "fs.read"),
    ("libgit2_sys::git_reference_next*", "fs.read"),
    ("libgit2_sys::git_reference_resolve", "fs.read"),
    ("libgit2_sys::git_reference_peel", "fs.read"),
    ("libgit2_sys::git_reference_foreach*", "fs.read"),
    ("libgit2_sys::git_object_peel", "fs.read"),
    ("libgit2_sys::git_commit_parent", "fs.read"),
    ("libgit2_sys::git_commit_tree", "fs.read"),
    ("libgit2_sys::git_commit_nth_gen_ancestor", "fs.read"),
    ("libgit2_sys::git_tree_entry_to_object", "fs.read"),
    ("libgit2_sys::git_tree_entry_bypath", "fs.read"),
    ("libgit2_sys::git_revparse*", "fs.read"),
    ("libgit2_sys::git_revwalk_next", "fs.read"),
    ("libgit2_sys::git_revwalk_push*", "fs.read"),
    ("libgit2_sys::git_revwalk_hide*", "fs.read"),
    ("libgit2_sys::git_merge_base*", "fs.read"),
    ("libgit2_sys::git_merge_analysis*", "fs.read"),
    ("libgit2_sys::git_merge_commits", "fs.read"),
    ("libgit2_sys::git_merge_trees", "fs.read"),
    ("libgit2_sys::git_graph_*", "fs.read"),
    ("libgit2_sys::git_describe_commit", "fs.read"),
    ("libgit2_sys::git_describe_workdir", "fs.read"),
    ("libgit2_sys::git_odb_read*", "fs.read"),
    ("libgit2_sys::git_odb_exists*", "fs.read"),
    ("libgit2_sys::git_odb_open", "fs.read"),
    ("libgit2_sys::git_odb_foreach", "fs.read"),
    ("libgit2_sys::git_branch_lookup", "fs.read"),
    ("libgit2_sys::git_branch_iterator_new", "fs.read"),
    ("libgit2_sys::git_branch_next", "fs.read"),
    ("libgit2_sys::git_branch_upstream*", "fs.read"),
    ("libgit2_sys::git_branch_remote_name", "fs.read"),
    ("libgit2_sys::git_tag_list*", "fs.read"),
    ("libgit2_sys::git_tag_foreach", "fs.read"),
    ("libgit2_sys::git_remote_lookup", "fs.read"),
    ("libgit2_sys::git_remote_list", "fs.read"),
    ("libgit2_sys::git_config_open*", "fs.read"),
    ("libgit2_sys::git_config_find_*", "fs.read"),
    ("libgit2_sys::git_config_get_*", "fs.read"),
    ("libgit2_sys::git_config_snapshot", "fs.read"),
    ("libgit2_sys::git_config_iterator*", "fs.read"),
    ("libgit2_sys::git_config_multivar_iterator_new", "fs.read"),
    ("libgit2_sys::git_config_foreach*", "fs.read"),
    ("libgit2_sys::git_attr_get*", "fs.read"),
    ("libgit2_sys::git_ignore_path_is_ignored", "fs.read"),
    ("libgit2_sys::git_submodule_lookup", "fs.read"),
    ("libgit2_sys::git_submodule_foreach", "fs.read"),
    ("libgit2_sys::git_submodule_open", "fs.read"),
    ("libgit2_sys::git_submodule_status", "fs.read"),
    ("libgit2_sys::git_submodule_reload*", "fs.read"),
    ("libgit2_sys::git_worktree_lookup", "fs.read"),
    ("libgit2_sys::git_worktree_list", "fs.read"),
    ("libgit2_sys::git_worktree_validate", "fs.read"),
    ("libgit2_sys::git_worktree_is_locked", "fs.read"),
    ("libgit2_sys::git_mailmap_from_repository", "fs.read"),
    ("libgit2_sys::git_blame_file", "fs.read"),
    ("libgit2_sys::git_pathspec_match_workdir", "fs.read"),
    ("libgit2_sys::git_note_read", "fs.read"),
    ("libgit2_sys::git_stash_foreach", "fs.read"),
    ("libgit2_sys::git_reflog_read", "fs.read"),
    ("libgit2_sys::git_annotated_commit_lookup", "fs.read"),
    ("libgit2_sys::git_annotated_commit_from_*", "fs.read"),
    ("libgit2_sys::git_signature_default", "fs.read"),
    ("libgit2_sys::git_repository_init", "fs.write"),
    ("libgit2_sys::git_repository_init_ext", "fs.write"),
    ("libgit2_sys::git_repository_set_head*", "fs.write"),
    ("libgit2_sys::git_repository_set_workdir", "fs.write"),
    ("libgit2_sys::git_repository_state_cleanup", "fs.write"),
    ("libgit2_sys::git_index_write*", "fs.write"),
    ("libgit2_sys::git_index_add_bypath", "fs.write"),
    ("libgit2_sys::git_index_add_all", "fs.write"),
    ("libgit2_sys::git_index_remove_bypath", "fs.write"),
    ("libgit2_sys::git_index_remove_all", "fs.write"),
    ("libgit2_sys::git_index_update_all", "fs.write"),
    ("libgit2_sys::git_checkout_head", "fs.write"),
    ("libgit2_sys::git_checkout_index", "fs.write"),
    ("libgit2_sys::git_checkout_tree", "fs.write"),
    ("libgit2_sys::git_reset*", "fs.write"),
    ("libgit2_sys::git_commit_create", "fs.write"),
    ("libgit2_sys::git_commit_create_with_signature", "fs.write"),
    ("libgit2_sys::git_commit_amend", "fs.write"),
    ("libgit2_sys::git_tag_create*", "fs.write"),
    ("libgit2_sys::git_tag_annotation_create", "fs.write"),
    ("libgit2_sys::git_tag_delete", "fs.write"),
    ("libgit2_sys::git_reference_create*", "fs.write"),
    ("libgit2_sys::git_reference_symbolic_create*", "fs.write"),
    ("libgit2_sys::git_reference_set_target", "fs.write"),
    ("libgit2_sys::git_reference_symbolic_set_target", "fs.write"),
    ("libgit2_sys::git_reference_rename", "fs.write"),
    ("libgit2_sys::git_reference_delete", "fs.write"),
    ("libgit2_sys::git_branch_create*", "fs.write"),
    ("libgit2_sys::git_branch_delete", "fs.write"),
    ("libgit2_sys::git_branch_move", "fs.write"),
    ("libgit2_sys::git_branch_set_upstream", "fs.write"),
    ("libgit2_sys::git_config_set_*", "fs.write"),
    ("libgit2_sys::git_config_delete_*", "fs.write"),
    ("libgit2_sys::git_blob_create*", "fs.write"),
    ("libgit2_sys::git_odb_write*", "fs.write"),
    ("libgit2_sys::git_odb_open_wstream", "fs.write"),
    ("libgit2_sys::git_tree_create_updated", "fs.write"),
    ("libgit2_sys::git_treebuilder_write", "fs.write"),
    ("libgit2_sys::git_stash_save*", "fs.write"),
    ("libgit2_sys::git_stash_apply", "fs.write"),
    ("libgit2_sys::git_stash_pop", "fs.write"),
    ("libgit2_sys::git_stash_drop", "fs.write"),
    ("libgit2_sys::git_merge", "fs.write"),
    ("libgit2_sys::git_rebase_init", "fs.write"),
    ("libgit2_sys::git_rebase_open", "fs.write"),
    ("libgit2_sys::git_rebase_next", "fs.write"),
    ("libgit2_sys::git_rebase_commit", "fs.write"),
    ("libgit2_sys::git_rebase_finish", "fs.write"),
    ("libgit2_sys::git_rebase_abort", "fs.write"),
    ("libgit2_sys::git_cherrypick", "fs.write"),
    ("libgit2_sys::git_revert", "fs.write"),
    ("libgit2_sys::git_apply", "fs.write"),
    ("libgit2_sys::git_note_create", "fs.write"),
    ("libgit2_sys::git_note_remove", "fs.write"),
    ("libgit2_sys::git_remote_create", "fs.write"),
    ("libgit2_sys::git_remote_create_with_fetchspec", "fs.write"),
    ("libgit2_sys::git_remote_delete", "fs.write"),
    ("libgit2_sys::git_remote_rename", "fs.write"),
    ("libgit2_sys::git_remote_set_url", "fs.write"),
    ("libgit2_sys::git_remote_set_pushurl", "fs.write"),
    ("libgit2_sys::git_remote_add_fetch", "fs.write"),
    ("libgit2_sys::git_remote_add_push", "fs.write"),
    ("libgit2_sys::git_remote_update_tips", "fs.write"),
    ("libgit2_sys::git_remote_prune", "fs.write"),
    ("libgit2_sys::git_submodule_add_setup", "fs.write"),
    ("libgit2_sys::git_submodule_add_finalize", "fs.write"),
    ("libgit2_sys::git_submodule_init", "fs.write"),
    ("libgit2_sys::git_submodule_update", "fs.write"),
    ("libgit2_sys::git_submodule_sync", "fs.write"),
    ("libgit2_sys::git_submodule_set_*", "fs.write"),
    ("libgit2_sys::git_submodule_clone", "fs.write"),
    ("libgit2_sys::git_worktree_add", "fs.write"),
    ("libgit2_sys::git_worktree_prune", "fs.write"),
    ("libgit2_sys::git_worktree_lock", "fs.write"),
    ("libgit2_sys::git_worktree_unlock", "fs.write"),
    ("libgit2_sys::git_packbuilder_write", "fs.write"),
    ("libgit2_sys::git_indexer_new", "fs.write"),
    ("libgit2_sys::git_indexer_append", "fs.write"),
    ("libgit2_sys::git_indexer_commit", "fs.write"),
    ("libgit2_sys::git_reflog_write", "fs.write"),
    ("libgit2_sys::git_reflog_delete", "fs.write"),
    ("libgit2_sys::git_reflog_rename", "fs.write"),
    ("libgit2_sys::git_clone", "net+fs.write"),
    ("libgit2_sys::git_remote_connect", "net"),
    ("libgit2_sys::git_remote_fetch", "net+fs.write"),
    ("libgit2_sys::git_remote_download", "net+fs.write"),
    ("libgit2_sys::git_remote_push", "net+fs.write"),
    ("libgit2_sys::git_remote_ls", "net+fs.write"),
    ("libgit2_sys::git_signature_now", "time"),
    ("libgit2_sys::git_reference_iterator_free", ""),
    ("libgit2_sys::git_config_iterator_free", ""),
    ("libgit2_sys::git_stash_save_options_init", ""),
    ("libc::chown", "fs.write"),
    ("libc::fchown", "fs.write"),
    ("libc::lchown", "fs.write"),
    ("libc::fchownat", "fs.write"),
    ("libc::chmod", "fs.write"),
    ("libc::fchmod", "fs.write"),
    ("libc::fchmodat", "fs.write"),
    ("libc::unlink", "fs.write"),
    ("libc::unlinkat", "fs.write"),
    ("libc::rename", "fs.write"),
    ("libc::renameat", "fs.write"),
    ("libc::renameat2", "fs.write"),
    ("libc::mkdir", "fs.write"),
    ("libc::mkdirat", "fs.write"),
    ("libc::rmdir", "fs.write"),
    ("libc::symlink", "fs.write"),
    ("libc::symlinkat", "fs.write"),
    ("libc::link", "fs.write"),
    ("libc::linkat", "fs.write"),
    ("libc::utimes", "fs.write"),
    ("libc::futimes", "fs.write"),
    ("libc::lutimes", "fs.write"),
    ("libc::utimensat", "fs.write"),
    ("libc::futimens", "fs.write"),
    ("libc::truncate", "fs.write"),
    ("libc::ftruncate", "fs.write"),
    ("libc::setxattr", "fs.write"),
    ("libc::lsetxattr", "fs.write"),
    ("libc::fsetxattr", "fs.write"),
    ("libc::removexattr", "fs.write"),
    ("libc::lremovexattr", "fs.write"),
    ("libc::fremovexattr", "fs.write"),
    ("libc::creat", "fs.write"),
    ("libc::mknod", "fs.write"),
    ("libc::mknodat", "fs.write"),
    ("libc::mkfifo", "fs.write"),
    ("libc::stat", "fs.read"),
    ("libc::lstat", "fs.read"),
    ("libc::fstat", "fs.read"),
    ("libc::fstatat", "fs.read"),
    ("libc::readlink", "fs.read"),
    ("libc::readlinkat", "fs.read"),
    ("libc::access", "fs.read"),
    ("libc::faccessat", "fs.read"),
    ("libc::opendir", "fs.read"),
    ("libc::readdir", "fs.read"),
    ("libc::realpath", "fs.read"),
    ("libc::getxattr", "fs.read"),
    ("libc::lgetxattr", "fs.read"),
    ("libc::fgetxattr", "fs.read"),
    ("libc::listxattr", "fs.read"),
    ("libc::llistxattr", "fs.read"),
    ("libc::flistxattr", "fs.read"),
    ("libc::fork", "process"),
    ("libc::vfork", "process"),
    ("libc::execv", "process"),
    ("libc::execve", "process"),
    ("libc::execvp", "process"),
    ("libc::execvpe", "process"),
    ("libc::posix_spawn", "process"),
    ("libc::posix_spawnp", "process"),
    ("libc::system", "process"),
    ("libc::kill", "process"),
    ("libc::getenv", "env"),
    // OS settings read like the environment: the Windows registry, macOS SystemConfiguration.
    ("windows_registry", "env"),
    ("winreg", "env"),
    ("system_configuration::dynamic_store", "env"),
    ("system_configuration::preferences", "env"),
    ("windows_sys::Win32::System::Registry", "env"),
    ("windows::Win32::System::Registry", "env"),
    ("libc::setenv", "env"),
    ("libc::unsetenv", "env"),
    ("libc::putenv", "env"),
    ("libc::socket", "net"),
    ("libc::connect", "net"),
    ("libc::bind", "net"),
    ("libc::listen", "net"),
    ("libc::accept", "net"),
    ("libc::sendto", "net"),
    ("libc::recvfrom", "net"),
    ("libc::getaddrinfo", "net"),
    // Values in memory: building or reading one touches no file.
    ("std::fs::FileTimes", ""),
    ("std::fs::Metadata", ""),
    ("std::fs::Permissions", ""),
    ("std::fs::FileType", ""),
    // A file's descriptor or handle: a number in memory.
    ("std::fs::File::as_raw_fd", ""),
    ("std::fs::File::as_fd", ""),
    ("std::fs::File::into_raw_fd", ""),
    ("std::fs::File::as_raw_handle", ""),
    ("std::fs::File::as_handle", ""),
    ("std::fs::File::into_raw_handle", ""),
    ("std::fs", "fs"),
    // Not `File`'s: `File::open(p).ok()` is `Result::ok`, and these do no I/O.
    ("std::fs::File::ok", ""),
    ("std::fs::File::err", ""),
    ("std::fs::File::map", ""),
    ("std::fs::File::map_err", ""),
    ("std::fs::File::and_then", ""),
    ("std::fs::File::or_else", ""),
    ("std::fs::File::unwrap_or_else", ""),
    ("std::fs::File::is_ok", ""),
    ("std::fs::File::is_err", ""),
    ("std::fs::File::as_ref", ""),
    ("std::fs::File::as_mut", ""),
    ("std::fs::File::take", ""),
    ("std::fs::File::by_ref", ""),
    ("std::fs::File::from", ""),
    ("std::fs::File::from_raw_fd", ""),
    ("std::fs::File::from_raw_handle", ""),
    ("std::fs::File::into", ""),
    ("std::fs::File::chain", ""),
    ("std::fs::File::as_raw_handle", ""),
    ("std::fs::File::into_raw_handle", ""),
    // `DirBuilder::new().recursive(true)` makes nothing; `create` does.
    ("std::fs::DirBuilder", ""),
    ("std::fs::DirBuilder::create", "fs.write"),
    // The Windows calls behind std::fs, for crates that make them directly.
    ("windows_sys::Win32::Storage::FileSystem::MoveFileExW", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::MoveFileW", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::MoveFileExA", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::DeleteFileW", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::DeleteFileA", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::SetFileAttributesW", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::SetFileAttributesA", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::CreateDirectoryW", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::RemoveDirectoryW", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::CopyFileW", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::CopyFileExW", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::ReplaceFileW", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::SetFileInformationByHandle", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::WriteFile", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::SetEndOfFile", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::CreateHardLinkW", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::CreateSymbolicLinkW", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::SetFileTime", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::FlushFileBuffers", "fs.write"),
    ("windows_sys::Win32::Storage::FileSystem::GetFileAttributesW", "fs.read"),
    ("windows_sys::Win32::Storage::FileSystem::GetFileAttributesA", "fs.read"),
    ("windows_sys::Win32::Storage::FileSystem::GetFileAttributesExW", "fs.read"),
    ("windows_sys::Win32::Storage::FileSystem::ReadFile", "fs.read"),
    ("windows_sys::Win32::Storage::FileSystem::FindFirstFileW", "fs.read"),
    ("windows_sys::Win32::Storage::FileSystem::FindNextFileW", "fs.read"),
    ("windows_sys::Win32::Storage::FileSystem::GetFileInformationByHandle", "fs.read"),
    ("windows_sys::Win32::Storage::FileSystem::GetFileInformationByHandleEx", "fs.read"),
    ("windows_sys::Win32::Storage::FileSystem::GetFinalPathNameByHandleW", "fs.read"),
    ("windows_sys::Win32::Storage::FileSystem::GetFileSizeEx", "fs.read"),
    ("windows_sys::Win32::Storage::FileSystem::GetFileType", "fs.read"),
    ("windows_sys::Win32::Storage::FileSystem::CreateFileW", "fs"),
    ("windows_sys::Win32::Storage::FileSystem::CreateFileA", "fs"),
    ("windows_sys::Win32::Storage::FileSystem::ReOpenFile", "fs"),
    ("windows::Win32::Storage::FileSystem::MoveFileExW", "fs.write"),
    ("windows::Win32::Storage::FileSystem::MoveFileW", "fs.write"),
    ("windows::Win32::Storage::FileSystem::MoveFileExA", "fs.write"),
    ("windows::Win32::Storage::FileSystem::DeleteFileW", "fs.write"),
    ("windows::Win32::Storage::FileSystem::DeleteFileA", "fs.write"),
    ("windows::Win32::Storage::FileSystem::SetFileAttributesW", "fs.write"),
    ("windows::Win32::Storage::FileSystem::SetFileAttributesA", "fs.write"),
    ("windows::Win32::Storage::FileSystem::CreateDirectoryW", "fs.write"),
    ("windows::Win32::Storage::FileSystem::RemoveDirectoryW", "fs.write"),
    ("windows::Win32::Storage::FileSystem::CopyFileW", "fs.write"),
    ("windows::Win32::Storage::FileSystem::CopyFileExW", "fs.write"),
    ("windows::Win32::Storage::FileSystem::ReplaceFileW", "fs.write"),
    ("windows::Win32::Storage::FileSystem::SetFileInformationByHandle", "fs.write"),
    ("windows::Win32::Storage::FileSystem::WriteFile", "fs.write"),
    ("windows::Win32::Storage::FileSystem::SetEndOfFile", "fs.write"),
    ("windows::Win32::Storage::FileSystem::CreateHardLinkW", "fs.write"),
    ("windows::Win32::Storage::FileSystem::CreateSymbolicLinkW", "fs.write"),
    ("windows::Win32::Storage::FileSystem::SetFileTime", "fs.write"),
    ("windows::Win32::Storage::FileSystem::FlushFileBuffers", "fs.write"),
    ("windows::Win32::Storage::FileSystem::GetFileAttributesW", "fs.read"),
    ("windows::Win32::Storage::FileSystem::GetFileAttributesA", "fs.read"),
    ("windows::Win32::Storage::FileSystem::GetFileAttributesExW", "fs.read"),
    ("windows::Win32::Storage::FileSystem::ReadFile", "fs.read"),
    ("windows::Win32::Storage::FileSystem::FindFirstFileW", "fs.read"),
    ("windows::Win32::Storage::FileSystem::FindNextFileW", "fs.read"),
    ("windows::Win32::Storage::FileSystem::GetFileInformationByHandle", "fs.read"),
    ("windows::Win32::Storage::FileSystem::GetFileInformationByHandleEx", "fs.read"),
    ("windows::Win32::Storage::FileSystem::GetFinalPathNameByHandleW", "fs.read"),
    ("windows::Win32::Storage::FileSystem::GetFileSizeEx", "fs.read"),
    ("windows::Win32::Storage::FileSystem::GetFileType", "fs.read"),
    ("windows::Win32::Storage::FileSystem::CreateFileW", "fs"),
    ("windows::Win32::Storage::FileSystem::CreateFileA", "fs"),
    ("windows::Win32::Storage::FileSystem::ReOpenFile", "fs"),
    ("std::net", "net"),
    ("tokio::net", "net"),
    // Addresses are values: parsing and building one does no I/O (`ToSocketAddrs` resolves).
    ("std::net::IpAddr", ""),
    ("std::net::Ipv4Addr", ""),
    ("std::net::Ipv6Addr", ""),
    ("std::net::SocketAddr", ""),
    ("std::net::SocketAddrV4", ""),
    ("std::net::SocketAddrV6", ""),
    ("std::net::AddrParseError", ""),
    ("std::net::Shutdown", ""),
    // Connection builders: only serving or handshaking on a connection does I/O.
    ("hyper::server::conn::http1::Builder", ""),
    ("hyper::server::conn::http2::Builder", ""),
    ("hyper::client::conn::http1::Builder", ""),
    ("hyper::client::conn::http2::Builder", ""),
    ("hyper::server::conn::http1::Builder::serve_connection", "net"),
    ("hyper::server::conn::http2::Builder::serve_connection", "net"),
    ("hyper::client::conn::http1::Builder::handshake", "net"),
    ("hyper::client::conn::http2::Builder::handshake", "net"),
    ("reqwest", "net"),
    // Values in memory: headers, URLs, methods and status codes send nothing.
    ("reqwest::header", ""),
    ("reqwest::Url", ""),
    ("reqwest::Method", ""),
    ("reqwest::StatusCode", ""),
    ("reqwest::Version", ""),
    ("hyper::header", ""),
    ("hyper::Uri", ""),
    // Values: building and taking apart a request or response does no I/O.
    ("hyper::Request", ""),
    ("hyper::Response", ""),
    ("hyper::Version", ""),
    ("hyper::Error", ""),
    ("hyper::http", ""),
    ("hyper::body::Bytes", ""),
    ("hyper::body::Frame", ""),
    ("hyper::body::SizeHint", ""),
    ("hyper::ext", ""),
    ("hyper::Method", ""),
    ("hyper::StatusCode", ""),
    ("ureq", "net"),
    ("hyper", "net"),
    // FFI boundaries of common binding crates (fnreach skips `*-sys` crates when it summarizes
    // dependencies): the C functions that transfer data.
    ("curl_sys::curl_easy_perform", "net"),
    ("curl_sys::curl_easy_send", "net"),
    ("curl_sys::curl_easy_recv", "net"),
    ("curl_sys::curl_easy_upkeep", "net"),
    ("curl_sys::curl_multi_wait", "net"),
    ("curl_sys::curl_multi_poll", "net"),
    ("curl_sys::curl_multi_socket", "net"),
    ("curl_sys::curl_multi_socket_all", "net"),
    // A panic carried across a boundary (a callback, a thread) and raised again.
    ("std::panic::resume_unwind", "panic"),
    ("std::panic::panic_any", "panic"),
    // Windows: programs started through the shell or directly.
    ("windows_sys::Win32::UI::Shell::ShellExecuteW", "process"),
    ("windows_sys::Win32::UI::Shell::ShellExecuteA", "process"),
    ("windows_sys::Win32::UI::Shell::ShellExecuteExW", "process"),
    ("windows_sys::Win32::UI::Shell::ShellExecuteExA", "process"),
    ("windows_sys::Win32::UI::Shell::SHOpenFolderAndSelectItems", "process"),
    ("windows_sys::Win32::System::Threading::CreateProcessW", "process"),
    ("windows_sys::Win32::System::Threading::CreateProcessA", "process"),
    ("windows_sys::Win32::System::Threading::CreateProcessAsUserW", "process"),
    ("windows_sys::Win32::System::Threading::WinExec", "process"),
    ("windows::Win32::UI::Shell::ShellExecuteW", "process"),
    ("windows::Win32::UI::Shell::ShellExecuteA", "process"),
    ("windows::Win32::UI::Shell::ShellExecuteExW", "process"),
    ("windows::Win32::UI::Shell::ShellExecuteExA", "process"),
    ("windows::Win32::UI::Shell::SHOpenFolderAndSelectItems", "process"),
    ("windows::Win32::System::Threading::CreateProcessW", "process"),
    ("windows::Win32::System::Threading::CreateProcessA", "process"),
    ("windows::Win32::System::Threading::CreateProcessAsUserW", "process"),
    ("winapi::um::shellapi::ShellExecuteW", "process"),
    ("winapi::um::shellapi::ShellExecuteA", "process"),
    ("winapi::um::shellapi::ShellExecuteExW", "process"),
    ("winapi::um::processthreadsapi::CreateProcessW", "process"),
    ("winapi::um::processthreadsapi::CreateProcessA", "process"),
    ("windows_sys::Win32::System::Threading::CreateThread", "thread"),
    ("libc::pthread_create", "thread"),
    ("curl_sys::curl_multi_perform", "net"),
    ("curl_sys::curl_multi_socket_action", "net"),
    ("std::process", "process"),
    // `process` is starting, ending or waiting on a process: not reading this one's id or
    // building the values a `Command` takes.
    ("std::process::id", ""),
    ("std::process::Stdio", ""),
    ("std::process::ExitStatus", ""),
    ("std::process::ExitCode", ""),
    ("std::process::Output", ""),
    ("std::env", "env"),
    // String parsing and compile-time constants: no read of the environment.
    ("std::env::split_paths", ""),
    ("std::env::join_paths", ""),
    ("std::env::SplitPaths", ""),
    ("std::env::consts", ""),
    ("std::env::VarError", ""),
    ("std::time::SystemTime::now", "time"),
    ("std::time::Instant::now", "time"),
    ("chrono::Utc::now", "time"),
    ("chrono::Local::now", "time"),
    ("rand", "random"),
    ("std::thread::spawn", "thread"),
    // A scope exists to start threads in; `sleep` waits on the clock.
    ("std::thread::Builder::spawn", "thread"),
    ("std::thread::Builder::spawn_scoped", "thread"),
    ("std::thread::Builder::spawn_unchecked", "thread"),
    ("std::thread::scope", "thread"),
    ("std::thread::Scope::spawn", "thread"),
    ("std::thread::sleep", "time"),
    ("std::thread::sleep_ms", "time"),
    ("std::thread::park_timeout", "time"),
    ("tokio::time::sleep", "time"),
    ("tokio::time::timeout", "time"),
    ("tokio::time::interval", "time"),
    ("tokio::time::Instant::now", "time"),
    ("tokio::task::spawn", "thread"),
    ("tokio::task::spawn_blocking", "thread"),
    ("tokio::task::spawn_local", "thread"),
    ("tokio::runtime::Runtime::spawn", "thread"),
    ("tokio::runtime::Handle::spawn", "thread"),
    ("tokio::runtime::Runtime::spawn_blocking", "thread"),
    ("rayon::spawn", "thread"),
    ("rayon::scope", "thread"),
    ("rayon::join", "thread"),
    ("rayon::ThreadPoolBuilder::build", "thread"),
    ("rayon::ThreadPoolBuilder::build_global", "thread"),
    ("rayon_core::spawn", "thread"),
    ("rayon_core::scope", "thread"),
    ("rayon_core::join", "thread"),
    ("crossbeam::thread::scope", "thread"),
    ("crossbeam::scope", "thread"),
    ("crossbeam_utils::thread::scope", "thread"),
    ("async_std::task::spawn", "thread"),
    ("smol::spawn", "thread"),
    ("tokio::spawn", "thread"),
    ("std::io::stdin", "stdin"),
    ("std::io::stdout", "stdout"),
    ("std::io::stderr", "stderr"),
    // Reading and writing the standard streams through their handles.
    ("std::io::Stdin", "stdin"),
    ("std::io::StdinLock", "stdin"),
    ("std::io::Stdout", "stdout"),
    ("std::io::StdoutLock", "stdout"),
    ("std::io::Stderr", "stderr"),
    ("std::io::StderrLock", "stderr"),
    ("std::os::unix::net", "net"),
];

/// Rules for functions a SCIP index covers, applied before the project's own.
/// There, method calls on std types resolve, so `process` can mean what it
/// says (a child process is started) instead of "uses `std::process`". An
/// empty effect means "no effect".
const EXACT_RULES: &[(&str, &str)] = &[
    ("std::process", ""),
    ("std::process::Command::spawn", "process"),
    ("std::process::Command::output", "process"),
    ("std::process::Command::status", "process"),
    ("std::os::unix::process::CommandExt::exec", "process"),
    // An `OpenOptions` opens for writing only if a write mode is set on it.
    ("std::fs::OpenOptions", ""),
    ("std::fs::OpenOptions::write", "fs.write"),
    ("std::fs::OpenOptions::append", "fs.write"),
    ("std::fs::OpenOptions::create", "fs.write"),
    ("std::fs::OpenOptions::create_new", "fs.write"),
    ("std::fs::OpenOptions::truncate", "fs.write"),
    ("std::fs::OpenOptions::open", "fs.read"),
    ("std::fs::File::options", ""),
];

/// Methods of `Result` and `Option`, which a call on "what `File::open` returned" may be.
const WRAPPER_METHODS: &[&str] = &[
    "ok", "err", "map", "map_err", "and_then", "or_else", "unwrap_or_else", "unwrap_or", "unwrap_or_default", "unwrap", "expect", "is_ok", "is_err",
    "is_some", "is_none", "ok_or", "ok_or_else", "context", "with_context", "inspect_err", "transpose", "flatten",
];

/// Method names that are conversions, comparisons and walks of a value in memory wherever
/// they are defined. (Not `get`, `insert`, `send`, `read`, `next`, `lock`: a client or a file
/// has those.)
const PLAIN_METHODS: &[&str] = &[
    "clone", "cloned", "copied", "iter", "iter_mut", "into_iter", "len", "is_empty", "as_ref", "as_mut", "as_str", "as_slice", "as_bytes", "as_deref",
    "to_string", "to_owned", "into", "eq", "ne", "cmp", "partial_cmp", "hash", "is_some", "is_none", "is_ok", "is_err", "borrow", "borrow_mut", "map",
    "map_err", "and_then", "or_else", "ok", "err", "ok_or", "ok_or_else", "unwrap_or", "unwrap_or_else", "unwrap_or_default", "filter", "filter_map",
    "flat_map", "enumerate", "rev", "zip", "chain", "skip", "take", "any", "all", "count", "position", "fold", "for_each", "collect", "first", "last",
    "keys", "values", "contains", "contains_key", "starts_with", "ends_with", "trim", "chars", "bytes", "to_path_buf", "file_name", "extension",
    "parent", "display", "default",
];

/// In the text of a hole: a call on a private trait whose implementations fnreach cannot see.
const OWN_TRAIT: &str = "fnreach found no implementation of";

const PANIC_METHODS: &[&str] = &["unwrap", "expect", "unwrap_err", "expect_err"];

/// Methods of std types. For `x.get()` with an unknown receiver type, a std
/// method is far more likely than a crate method that shares the name, so
/// such calls are not linked by name (they still are when the receiver is `self`).
const COMMON_STD_METHODS: &[&str] = &[
    "new", "default", "len", "is_empty", "push", "push_str", "pop", "insert", "remove", "get", "get_mut",
    "contains", "contains_key", "iter", "iter_mut", "into_iter", "map", "map_err", "and_then", "or_else",
    "ok", "err", "ok_or", "ok_or_else", "unwrap_or", "unwrap_or_else", "unwrap_or_default", "is_some",
    "is_none", "is_ok", "is_err", "as_deref", "as_ref", "as_mut", "as_str", "as_slice", "as_bytes",
    "clone", "cloned", "copied", "to_string", "to_owned", "into", "from", "try_into", "try_from", "fmt",
    "eq", "ne", "cmp", "partial_cmp", "hash", "next", "peek", "collect", "join", "split", "splitn",
    "trim", "trim_start", "trim_end", "starts_with", "ends_with", "strip_prefix", "strip_suffix", "find",
    "filter", "filter_map", "flat_map", "chars", "bytes", "lines", "write", "write_all", "write_fmt",
    "read", "read_to_string", "flush", "extend", "first", "last", "sort", "sort_by", "sort_by_key",
    "dedup", "keys", "values", "entry", "or_insert", "or_insert_with", "or_default", "parse", "display",
    "take", "skip", "drain", "retain", "any", "all", "count", "sum", "max", "min", "max_by_key",
    "min_by_key", "zip", "rev", "enumerate", "replace", "to_lowercase", "to_uppercase", "chain", "fold",
    "for_each", "position", "borrow", "borrow_mut", "lock", "send", "recv", "split_at", "chunks",
    "windows", "is_dir", "is_file", "exists", "file_name", "extension", "parent", "to_path_buf",
    "then", "then_some", "then_with",
    "with_capacity", "capacity", "truncate", "clear", "append", "deref", "deref_mut", "drop", "index",
];

/// Effects of functions in other crates of the workspace (path dependencies, analyzed with
/// the same index), by path as a caller names them: effect, witness there, possible only.
/// Two kinds of keys hold no function (a path has no space): `type P` for a type alias, with
/// one entry (its type parameters, comma-separated; what it stands for, with absolute paths),
/// `crate NAME` for each crate summarized, with none, and `calls P` for a function `P` of
/// another crate that holes wait on (see `Hole::via`) and that it calls.
pub type Extern = HashMap<String, Vec<(String, String, bool)>>;

/// How the chain of an `ExtSite` starts when only the place is known: one of the distinct
/// places a dependency's function does the effect (from its `places P` key).
pub const PLACE_ONLY: &str = "(...) -> ";

/// The `Extern` entries for the type aliases of `k`, a dependency named `prefix` (`name::`).
/// Where `f` and the closures written in it return an error, panic or warn (`Func::exits`), in
/// source order, one per line.
pub fn exits_of(k: &Crate, f: &Func) -> Vec<(usize, String, String, String)> {
    let mut all: Vec<(usize, String, String, String)> = f.exits.clone();
    for g in k.fns.values().filter(|g| g.owner.as_deref() == Some(f.id.as_str())) {
        all.extend(g.exits.iter().cloned());
    }
    all.sort_by_key(|e| e.0);
    // `Err(anyhow!(..))`: one exit.
    all.dedup_by_key(|e| e.0);
    all
}

pub fn alias_entries(k: &Crate, prefix: &str) -> Vec<(String, Vec<(String, String, bool)>)> {
    let r = Resolver::new(k);
    let mut out = vec![];
    for (mpath, m) in &k.modules {
        for (name, (params, d)) in &m.aliases {
            let params: Vec<String> = params.iter().map(|p| p.split('=').next().unwrap_or(p).to_string()).collect();
            let params = &params;
            let Some(target) = type_text(&r, mpath, d, params, prefix) else { continue };
            let Some(rest) = format!("{mpath}::{name}").strip_prefix("crate::").map(str::to_string) else { continue };
            out.push((format!("type {prefix}{rest}"), vec![(params.join(","), target, false)]));
        }
    }
    out
}

/// `d` as text with absolute paths (`crate::` as `prefix`), for another crate to read.
fn type_text(r: &Resolver, module: &str, d: &DTy, params: &[String], prefix: &str) -> Option<String> {
    let abs = |segs: &[String]| -> String {
        if segs.len() == 1 && params.contains(&segs[0]) {
            return segs[0].clone();
        }
        let p = r.resolve(module, None, segs);
        match p.strip_prefix("crate::") {
            Some(rest) => format!("{prefix}{rest}"),
            None => p,
        }
    };
    Some(match d {
        DTy::Path { segs, args } => {
            let args: Vec<String> = args
                .iter()
                .map(|a| a.as_ref().and_then(|a| type_text(r, module, a, params, prefix)).unwrap_or_else(|| "_".into()))
                .collect();
            if args.is_empty() {
                abs(segs)
            } else {
                format!("{}<{}>", abs(segs), args.join(", "))
            }
        }
        DTy::Dyn { segs, item } => match item.as_ref().and_then(|i| type_text(r, module, i, params, prefix)) {
            Some(i) => format!("dyn {}<Item = {i}>", abs(segs)),
            None => format!("dyn {}", abs(segs)),
        },
    })
}

/// A call site: the functions it can run, the line, how it was found, and what its
/// arguments say (see `Func::const_args`).
type Site = (Vec<String>, usize, Hop, Option<CallArgs>);

/// What the first pass finds for one function: its call sites, the effects of its own code
/// (and which of those are only possible), where each effect comes from, and the targets of
/// each call by the position of its name.
type Link = (
    Vec<Site>,
    EffectMap,
    BTreeSet<String>,
    Vec<(Guard, Src)>,
    BTreeMap<(usize, usize), Vec<String>>,
    Vec<Hole>,
    EffectMap,
);

/// How a call's targets were found (see `Hop`).
#[derive(Clone, Copy, PartialEq)]
enum How {
    Exact,
    Name,
    Impl,
    Value,
}

/// Per function: the closures each call of a stored closure may run, line, column.
type StoredCalls = BTreeMap<String, Vec<(Vec<String>, usize, usize)>>;

/// The struct a field-rooted value comes from, and the field: `self.work` -> (`Self`, "work");
/// `self.hooks.iter()`'s elements -> (`Self`, "hooks").
fn field_root(t: &RTy) -> Option<(&RTy, &str)> {
    match t {
        RTy::Field(b, n) => Some((b, n.as_str())),
        RTy::Elem(b) | RTy::Unwrap(b) | RTy::Part(b, _) | RTy::MRet(b, _) | RTy::Wrap(_, b) => field_root(b),
        _ => None,
    }
}

/// The named field a value comes out of, and what the field is of: `self.filter.0` -> `self`, `filter`.
fn named_field(t: &RTy) -> Option<(&RTy, &str)> {
    match t {
        RTy::Field(b, n) => if n.starts_with(|c: char| c.is_ascii_digit()) { named_field(b) } else { Some((b, n.as_str())) },
        RTy::Elem(b) | RTy::Unwrap(b) | RTy::Part(b, _) | RTy::MRet(b, _) | RTy::Wrap(_, b) => named_field(b),
        _ => None,
    }
}

/// Does a type have a closure in it (`Box<dyn FnOnce(..)>`, `Vec<Arc<dyn Fn(..)>>`)?
fn holds_closure(t: &Ty) -> bool {
    match t {
        Ty::Trait(p) => matches!(last_seg(p), "Fn" | "FnMut" | "FnOnce"),
        Ty::P { args, .. } => args.iter().flatten().any(holds_closure),
        Ty::Iter(t) => holds_closure(t),
        Ty::ExtAny(_) => false,
    }
}

/// Std methods that keep a value given to them in their receiver.
const STORING_METHODS: &[&str] =
    &["push", "push_back", "push_front", "insert", "or_insert", "set", "replace", "get_or_insert", "extend"];

/// `crate::a::Work<T>` -> `Work`.
/// The name of the type an impl is for: `&'a mut Vec<T>` -> `Vec`; slices and arrays are
/// `Vec`s, as in `DTy`.
fn impl_base(st: &str) -> &str {
    let t = st.rsplit([' ', '&', '*']).next().unwrap_or(st);
    if t.starts_with('[') {
        return "Vec";
    }
    short_ty(t)
}

/// A path into the code of one of the dependencies fnreach has summaries of (`roots`), not std.
fn outside_lib(p: &str, roots: &BTreeSet<String>) -> bool {
    let root = p.split("::").next().unwrap_or("");
    p.contains("::") && !matches!(root, "std" | "core" | "alloc") && roots.contains(root)
}

/// The first trait bound of the type parameter `name` in a signature's token string, as
/// written: `fn get < 'de , T : serde :: Deserialize < 'de > >` -> `["serde", "Deserialize"]`.
fn param_bound(sig: &str, name: &str) -> Option<Vec<String>> {
    let t: Vec<&str> = sig.split_whitespace().collect();
    for i in 1..t.len().saturating_sub(2) {
        if t[i] != name || t[i + 1] != ":" || !matches!(t[i - 1], "<" | "," | "where") {
            continue;
        }
        let mut segs = vec![];
        let mut j = i + 2;
        while let Some(w) = t.get(j) {
            if w.is_empty() || !w.chars().all(|c| c.is_alphanumeric() || c == '_') {
                break;
            }
            segs.push(w.to_string());
            if t.get(j + 1) != Some(&"::") {
                break;
            }
            j += 2;
        }
        if !segs.is_empty() {
            return Some(segs);
        }
    }
    None
}

fn short_ty(p: &str) -> &str {
    last_seg(p.split('<').next().unwrap_or(p).trim())
}

/// Calls of closures kept in struct fields (`(self.work)(state)` in `Work::call`): for each
/// function, (the closures each such call may run, line, column). A closure may be in a
/// struct's field if it is handed to one of the struct's functions or to one that returns
/// the struct (`Work::new(move |state| ..)`), written in a literal of the struct, or put
/// in one of its fields. Which field it ends up in is not followed.
fn stored_closure_calls(
    k: &Crate,
    guess: &Guess,
    ids: &[String],
    links: &[Link],
) -> StoredCalls {
    let mut out: StoredCalls = BTreeMap::new();
    if !k.fns.values().any(|f| !f.fn_calls.is_empty()) {
        return out;
    }
    let at: HashMap<&str, &BTreeMap<(usize, usize), Vec<String>>> =
        ids.iter().zip(links).map(|(id, l)| (id.as_str(), &l.4)).collect();
    // The struct a field-rooted value belongs to, if that field can hold a closure.
    let holder = |f: &Func, t: &RTy, need_closure: bool| -> Option<String> {
        let (base, name) = field_root(t)?;
        let Ty::P { path, .. } = guess.ty(f, base, 0)? else { return None };
        let short = short_ty(&path).to_string();
        if need_closure {
            let (m, d) = guess.fields.get(&(short.clone(), name.to_string()))?.as_ref()?;
            if !guess.decl(d, m, Some(&short)).is_some_and(|t| holds_closure(&t)) {
                return None;
            }
        }
        Some(short)
    };
    // Closure -> the body it is written in: its owner or an enclosing closure.
    let parent_of: HashMap<&str, &str> =
        k.fns.values().flat_map(|g| g.closures.iter().map(move |(c, _, _)| (c.as_str(), g.id.as_str()))).collect();
    // Struct -> the closures that may be stored in it.
    let mut stored: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for c in k.fns.values() {
        let (Some(sink), Some(&parent)) = (&c.sink, parent_of.get(c.id.as_str())) else { continue };
        let pf = &k.fns[parent];
        let mut into: Vec<String> = vec![];
        match sink {
            Sink::Call { at: pos, recv } => {
                let targets = at.get(parent).and_then(|m| m.get(pos)).cloned().unwrap_or_default();
                for t in &targets {
                    let g = &k.fns[t];
                    into.extend(g.self_ty.as_deref().map(|s| short_ty(s).to_string()));
                    into.extend(g.ret_types.iter().map(|r| short_ty(r).to_string()));
                }
                // `self.hooks.push(Box::new(|..| ..))`: into the struct the field is in. Other
                // std methods (`self.v.iter().map(|x| ..)`) call the closure there and then.
                let method = pf.method_calls.iter().find(|(_, l, c, _)| (*l, *c) == *pos).map(|(m, ..)| m.as_str());
                if targets.is_empty() && method.is_some_and(|m| STORING_METHODS.contains(&m)) {
                    into.extend(recv.as_ref().and_then(|r| holder(pf, r, false)));
                }
            }
            Sink::Struct(segs) => into.push(short_ty(&guess.r.resolve(&pf.module, pf.self_ty.as_deref(), segs)).to_string()),
            Sink::Assign(t) => into.extend(holder(pf, t, false)),
        }
        for s in into {
            stored.entry(s).or_default().insert(c.id.clone());
        }
    }
    // Struct -> the functions named as field values in its literals.
    let mut stored_fns: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for g in k.fns.values() {
        for (st, fp) in &g.struct_fns {
            let p = guess.r.resolve(&g.module, g.self_ty.as_deref(), fp);
            if k.fns.contains_key(&p) {
                let s = short_ty(&guess.r.resolve(&g.module, g.self_ty.as_deref(), st)).to_string();
                stored_fns.entry(s).or_default().insert(p);
            }
        }
    }
    for id in ids {
        let f = &k.fns[id];
        for (t, line, col) in &f.fn_calls {
            let fns = holder(f, t, false).and_then(|s| stored_fns.get(&s));
            let Some(s) = holder(f, t, true) else {
                if let Some(fns) = fns {
                    out.entry(id.clone()).or_default().push((fns.iter().cloned().collect(), *line, *col));
                }
                continue;
            };
            let targets: Vec<String> =
                stored.get(&s).into_iter().flatten().chain(fns.into_iter().flatten()).filter(|c| *c != id).cloned().collect();
            if !targets.is_empty() {
                out.entry(id.clone()).or_default().push((targets, *line, *col));
            }
        }
    }
    out
}

/// Where a function's effects come from, and the `bool` parameter values they need.
enum Src {
    /// Effects of a std call, a macro or a call into another crate.
    Fx(Vec<String>),
    /// The effects of the targets of `sites[i]`.
    Site(usize),
}

pub fn analyze(k: &mut Crate, extra_rules: &BTreeMap<String, String>, scip: Option<&scip::Index>, ext: &Extern) {
    let own = |base: &[&[(&str, &str)]]| -> Vec<(String, String)> {
        let mut r: Vec<(String, String)> =
            base.iter().flat_map(|t| t.iter()).map(|(a, b)| (a.to_string(), b.to_string())).collect();
        r.extend(extra_rules.iter().map(|(a, b)| (a.clone(), b.clone())));
        r
    };
    let name_rules = own(&[RULES]);
    let exact_rules = own(&[RULES, EXACT_RULES]);

    // Without a SCIP index there is no type inference: `x.foo()` links to
    // crate methods named `foo` (an over-approximation, the safe direction
    // for "never does X" contracts), except that `self.foo()` links to the
    // method of the enclosing type, and common std method names are not
    // linked by name. Functions the index covers use its resolution instead.
    let mut by_name: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut by_type: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for f in k.fns.values() {
        if let Some(ty) = &f.self_ty {
            let m = last_seg(&f.name).to_string();
            by_type.entry((ty.clone(), m.clone())).or_default().push(f.id.clone());
            if f.is_method {
                by_name.entry(m).or_default().push(f.id.clone());
            }
        }
    }
    let exact = scip.map(|ix| Exact::new(k, ix));
    if let Some(x) = &exact {
        // Closures count as part of the function they are written in.
        let named = k.fns.values().filter(|f| f.owner.is_none());
        let (all, missed) = named.fold((0, 0), |(a, m), f| (a + 1, m + !x.covered.contains_key(&f.id) as usize));
        if missed > 0 {
            k.warnings.push(format!(
                "scip: {missed} of {all} functions are not in the index (cfg'd out for the indexed target, or the index is stale); their calls are resolved by name"
            ));
        }
    }

    let ids: Vec<String> = k.fns.keys().cloned().collect();
    // This crate's implementations of each trait, by the trait's name.
    let mut impls_of: HashMap<String, Vec<String>> = HashMap::new();
    for f in k.fns.values() {
        if let Some(t) = &f.trait_impl {
            impls_of.entry(last_seg(t.split('<').next().unwrap_or(t)).to_string()).or_default().push(f.id.clone());
        }
    }
    // This crate's readers and writers: their `Read`/`Write` methods are linked.
    let own_io: BTreeSet<String> = ["Read", "BufRead", "Write"]
        .iter()
        .flat_map(|t| impls_of.get(*t).into_iter().flatten())
        .filter_map(|id| k.fns[id].self_ty.as_deref().map(|s| short_ty(s).to_string()))
        .collect();
    // Every function of another crate called, for holes that wait on one (`Hole::via`).
    let called_ext: RefCell<BTreeSet<String>> = RefCell::default();
    // And by caller, with the line: `callers` of a dependency's function.
    let ext_calls: RefCell<BTreeMap<String, BTreeSet<(String, usize)>>> = RefCell::default();
    // Method calls in indexed functions that rust-analyzer could not resolve: they are not
    // linked, so an effect behind one would be missed. `LOD_DEBUG_UNRESOLVED=1` lists them.
    let unresolved: RefCell<Vec<String>> = RefCell::new(vec![]);
    // The parameters each function reads or writes (`Func::io_params`).
    let io_out: RefCell<BTreeMap<String, BTreeSet<(usize, bool)>>> = RefCell::default();
    let (links, stored_calls, mut ext_sites): (Vec<Link>, StoredCalls, BTreeMap<String, Vec<ExtSite>>) = {
        let r = Resolver::new(k);
        let guess = Guess::new(k, &r, &by_type, &by_name, ext);
        // This crate's implementations of traits of other crates (not std), by the short name
        // of the type: code of that crate handed a value of the type may call them back
        // (`T::deserialize(de)` runs `impl serde::Deserializer for Deserializer`'s methods).
        let mut callbacks: HashMap<String, Vec<String>> = HashMap::new();
        for g in k.fns.values() {
            let (Some(t), Some(st)) = (&g.trait_impl, &g.self_ty) else { continue };
            let segs: Vec<String> = t.split('<').next().unwrap_or(t).split("::").map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
            if outside_lib(&r.resolve(&g.module, None, &segs), &guess.roots) {
                callbacks.entry(short_ty(st).to_string()).or_default().push(g.id.clone());
            }
        }
        if let Some(x) = &exact {
            if std::env::var_os("FNREACH_EVAL_RESOLUTION").is_some() {
                eval_resolution(k, x, &guess);
            }
        }
        let ext_sites: RefCell<BTreeMap<String, Vec<ExtSite>>> = RefCell::default();
        let mut links: Vec<Link> = ids.iter()
            .map(|id| {
                let f = &k.fns[id];
                let mut sites: Vec<Site> = vec![];
                // Targets of each call, by the position of its name: where closures go.
                let mut at: BTreeMap<(usize, usize), Vec<String>> = BTreeMap::new();
                let mut srcs: Vec<(Guard, Src)> = vec![];
                let mut effects = EffectMap::new();
                let mut holes: Vec<Hole> = vec![];
                // Effects a call into another crate may have, that its summary could not rule out.
                let mut ext_unknown = EffectMap::new();
                // Effects of calls into other crates that are only possible there.
                let mut unsure_direct: BTreeSet<String> = BTreeSet::new();
                let guard = |line: usize, col: usize| f.guards.get(&(line, col)).cloned().unwrap_or_default();
                let mut site = |targets: Vec<String>, line: usize, col: usize, srcs: &mut Vec<(Guard, Src)>, how: How| {
                    let t: Vec<String> = targets.into_iter().filter(|t| t != id).collect();
                    at.entry((line, col)).or_default().extend(t.iter().cloned());
                    if !t.is_empty() {
                        let hop = if how == How::Name {
                            Hop::Name(t.len())
                        } else if how == How::Impl {
                            Hop::Impl(t.len())
                        } else if how == How::Value && t.iter().all(|t| !k.fns[t].sig_norm.starts_with("static ")) {
                            Hop::Value
                        } else if t.len() > 1 {
                            Hop::OneOf(t.len())
                        } else {
                            Hop::Call
                        };
                        srcs.push((guard(line, col), Src::Site(sites.len())));
                        sites.push((t, line, hop, f.const_args.get(&(line, col)).cloned()));
                    }
                };
                // A call to something outside the crate: its summary if it is in another crate
                // of the workspace, else the effect rules.
                // `maybe`: the call may not be to `p` at all (a method of a value whose type is
                // not known), so its effects are only possible.
                // The first line that calls into another crate's code (not std): code that may
                // call back this crate's implementations of its traits.
                let lib_call: std::cell::Cell<Option<usize>> = std::cell::Cell::new(None);
                let mut external = |p: &str, rules: &[(String, String)], line: usize, effects: &mut EffectMap, maybe: bool| -> Option<Vec<String>> {
                    if lib_call.get().is_none() && outside_lib(p, &guess.roots) {
                        lib_call.set(Some(line));
                    }
                    called_ext.borrow_mut().insert(p.to_string());
                    ext_calls.borrow_mut().entry(id.clone()).or_default().insert((p.to_string(), line));
                    if let Some(fx) = ext.get(p) {
                        for (e, chain, unsure) in fx {
                            if let Some(e) = e.strip_prefix('?') {
                                ext_unknown.entry(e.to_string()).or_insert(Reason::Extern { path: p.to_string(), line, chain: chain.clone() });
                                continue;
                            }
                            let unsure = *unsure || maybe;
                            ext_sites.borrow_mut().entry(id.clone()).or_default().push((e.clone(), p.to_string(), line, unsure, chain.clone()));
                            if !effects.contains_key(e) {
                                effects.insert(e.clone(), Reason::Extern { path: p.to_string(), line, chain: chain.clone() });
                                if unsure {
                                    unsure_direct.insert(e.clone());
                                }
                            } else if !unsure {
                                unsure_direct.remove(e);
                            }
                        }
                        // The other places it does them, for the list of distinct places
                        // (never a witness: the chain to them is not known here).
                        for (e, place, unsure) in ext.get(&format!("places {p}")).into_iter().flatten() {
                            ext_sites.borrow_mut().entry(id.clone()).or_default().push((
                                e.clone(),
                                p.to_string(),
                                line,
                                *unsure || maybe,
                                format!("{PLACE_ONLY}{place}"),
                            ));
                        }
                        return Some(fx.iter().filter(|(e, _, _)| !e.starts_with('?')).map(|(e, _, _)| e.clone()).collect());
                    }
                    if let Some(es) = match_rule(rules, p) {
                        // `net+fs.write`: a rule with several effects.
                        let es: Vec<String> = es.split('+').map(str::to_string).collect();
                        for e in &es {
                            ext_sites.borrow_mut().entry(id.clone()).or_default().push((e.clone(), p.to_string(), line, maybe, String::new()));
                            if !effects.contains_key(e) {
                                effects.insert(e.clone(), Reason::Direct { source: p.to_string(), line });
                                if maybe {
                                    unsure_direct.insert(e.clone());
                                }
                            } else if !maybe {
                                unsure_direct.remove(e);
                            }
                        }
                        return Some(es);
                    }
                    None
                };
                for (c, line, col) in &f.closures {
                    site(vec![c.clone()], *line, *col, &mut srcs, How::Exact);
                }
                for (e, src, line) in &f.direct {
                    effects.entry(e.clone()).or_insert(Reason::Direct { source: src.clone(), line: *line });
                    srcs.push((vec![], Src::Fx(vec![e.clone()])));
                }
                let covered = exact.as_ref().and_then(|x| x.covered.get(id).map(|&file| (x, file)));
                let rules = if covered.is_some() { &exact_rules } else { &name_rules };
                for (segs, line, col) in &f.refs {
                    let name = segs.last().map(String::as_str).unwrap_or("");
                    // A function kept as a value here, not run: see `Hop::Value`.
                    let exact = if f.value_refs.contains(&(*line, *col)) { How::Value } else { How::Exact };
                    if let Some(sym) = covered.and_then(|(x, file)| x.ix.at(file, *line, *col, name)) {
                        let (x, _) = covered.unwrap();
                        if x.ix.is_local(sym) {
                            continue;
                        }
                        let targets = x.targets(k, sym);
                        if !targets.is_empty() {
                            site(targets, *line, *col, &mut srcs, exact);
                            continue;
                        }
                        let (impls, how) = trait_impl_targets(k, &impls_of, x.ix, sym, None);
                        if !impls.is_empty() {
                            site(impls, *line, *col, &mut srcs, how);
                            continue;
                        }
                        // External: the defining path, and the path as written
                        // (re-exports such as `std::io::stdout` are only in the latter).
                        let mut fx = x.ix.path(sym).and_then(|p| external(&p, rules, *line, &mut effects, false));
                        if fx.is_none() {
                            let p = r.resolve(&f.module, f.self_ty.as_deref(), segs);
                            if !p.starts_with("crate::") {
                                fx = external(&p, rules, *line, &mut effects, false);
                            }
                        }
                        if let Some(fx) = fx {
                            srcs.push((guard(*line, *col), Src::Fx(fx)));
                        } else if let Some(h) = unsummarized(x, sym, ext, *line) {
                            holes.push(h);
                        }
                        continue;
                    }
                    // `T::deserialize(de)` with `T: serde::Deserialize<'de>`: a method of the
                    // trait the parameter is bound by, on a type only the caller knows. This
                    // crate's implementations of it, and the trait's own crate.
                    if let [ty, m] = &segs[..] {
                        if let Some(bound) = param_bound(&f.sig_norm, ty) {
                            let bp = r.resolve(&f.module, f.self_ty.as_deref(), &bound);
                            let short = last_seg(&bp);
                            let impls: Vec<String> = impls_of
                                .get(short)
                                .into_iter()
                                .flatten()
                                .chain(by_type.get(&(short.to_string(), m.clone())).into_iter().flatten().filter(|t| k.fns[*t].trait_default))
                                .filter(|t| last_seg(&k.fns[*t].name) == m && *t != id)
                                .cloned()
                                .collect();
                            if !bp.starts_with("crate::") {
                                if let Some(fx) = external(&format!("{bp}::{m}"), rules, *line, &mut effects, true) {
                                    srcs.push((guard(*line, *col), Src::Fx(fx)));
                                }
                                if lib_call.get().is_none() && outside_lib(&bp, &guess.roots) {
                                    lib_call.set(Some(*line));
                                }
                            }
                            site(impls, *line, *col, &mut srcs, How::Impl);
                            continue;
                        }
                    }
                    let p = r.resolve(&f.module, f.self_ty.as_deref(), segs);
                    let mut targets = fn_targets(k, &r.callable(p.clone()), &by_type);
                    // A name imported once per `cfg` (`use unix as sys;`, `use windows as
                    // sys;`): what the call is on each platform.
                    for alt in r.alt_paths(&f.module, f.self_ty.as_deref(), segs) {
                        for t in fn_targets(k, &r.callable(alt), &by_type) {
                            if !targets.contains(&t) {
                                targets.push(t);
                            }
                        }
                    }
                    // With receiver types, the mode set on an `OpenOptions` is seen (see
                    // `STD_BUILDERS`): `OpenOptions::new()` alone writes nothing.
                    let builder = p.starts_with("std::fs::OpenOptions") || p == "std::fs::File::options" || p == "std::process::Command::new";
                    let rules = if guess.on && builder { &exact_rules } else { rules };
                    if !targets.is_empty() {
                        site(targets, *line, *col, &mut srcs, exact);
                    } else if let Some(fx) = external(&p, rules, *line, &mut effects, false) {
                        srcs.push((guard(*line, *col), Src::Fx(fx)));
                    } else if let Some(h) = missing(&p, ext, *line) {
                        holes.push(h);
                    }
                }
                // This crate's `Iterator::next` (or `IntoIterator::into_iter`) implementations.
                let iter_impls = |m: &str| -> Vec<String> {
                    let tr = if m == "next" { "Iterator" } else { "IntoIterator" };
                    impls_of.get(tr).into_iter().flatten().filter(|t| last_seg(&k.fns[*t].name) == m).cloned().collect()
                };
                // Without an index, the same by method names: a loop over `v.iter().rev()` or
                // `text.lines()` walks a std iterator, unless this crate has a method of the
                // source's name (its own `fn iter`), whose result may be one of its iterators.
                // Set when the adapters a loop walks start from a variable or a parameter
                // (`lower.into_iter().chain(mixed)`): as a loop over that value itself.
                let ends_local = std::cell::Cell::new(false);
                let origin_by_name = |from: (usize, usize)| -> Option<Vec<String>> {
                    let mut from = from;
                    let mut into: Option<&str> = None;
                    for _ in 0..8 {
                        let Some((m, l, c)) = f.recv_call.get(&from) else {
                            if f.recv_direct.contains(&from) && f.recv_heads.get(&from).is_some_and(|(h, _, _)| h != "self") {
                                ends_local.set(true);
                                return None;
                            }
                            return into.and_then(|m| guess.by_name.get(m).filter(|v| !v.is_empty() && v.len() <= 40).cloned());
                        };
                        if STD_ITER_ADAPTERS.contains(&m.as_str()) {
                            from = (*l, *c);
                            into = None;
                        } else if m == "into_iter" {
                            from = (*l, *c);
                            into = Some("into_iter");
                        } else if m == "chain" || m == "zip" {
                            // The other iterator may be this crate's: only if the function
                            // names its type.
                            ends_local.set(true);
                            return None;
                        } else if STD_ITER_SOURCES.contains(&m.as_str()) {
                            return Some(guess.by_name.get(m.as_str()).cloned().unwrap_or_default());
                        } else {
                            // `self.parents().take_while(..)`: what this crate's methods of
                            // that name return.
                            return guess.by_name.get(m.as_str()).filter(|v| !v.is_empty() && v.len() <= 40).cloned();
                        }
                    }
                    None
                };
                // What an iterator a call at `from` works on comes from, following std adapters
                // (`.map(..).collect()`) back to the call they start from: `Some(fns)` for this
                // crate's functions, `Some([])` for a std collection's own iterator, `None` if
                // not known.
                let origin = |from: (usize, usize)| -> Option<Vec<String>> {
                    let Some((x, file)) = covered else { return origin_by_name(from) };
                    let mut from = from;
                    for _ in 0..8 {
                        let (m, l, c) = f.recv_call.get(&from)?;
                        let s = x.ix.at(file, *l, *c, m)?;
                        let gs = x.targets(k, s);
                        if !gs.is_empty() {
                            return Some(gs);
                        }
                        let p = x.ix.path(s)?;
                        if std::env::var_os("FNREACH_DEBUG_ITER").is_some() {
                            eprintln!("iter origin {id}:{l} .{m}() -> {p} owner {:?}", x.ix.owner(s));
                        }
                        if !["core::", "std::", "alloc::"].iter().any(|r| p.starts_with(r)) {
                            return None;
                        }
                        // A method of `Iterator` itself is an adapter: on to its receiver. One
                        // that takes another iterator, or walks the items, may run that one.
                        if !matches!(x.ix.owner(s).as_deref(), Some(o) if ITER_TRAITS.contains(&o)) {
                            return Some(vec![]);
                        }
                        if ["chain", "zip", "flat_map", "flatten", "interleave", "merge"].contains(&m.as_str()) {
                            return None;
                        }
                        from = (*l, *c);
                    }
                    None
                };
                // Keep of `impls` the types the functions in `gs` or this one name.
                let named_only = |impls: &mut Vec<String>, gs: &[String]| {
                    let mut named: BTreeSet<String> = f.refs.iter().flat_map(|(s, _, _)| s.iter().cloned()).collect();
                    named.extend(f.structs.iter().cloned());
                    named.extend(type_words(&f.display).into_iter().map(String::from));
                    for g in gs {
                        let g = &k.fns[g];
                        named.extend(g.refs.iter().flat_map(|(s, _, _)| s.iter().cloned()));
                        named.extend(g.structs.iter().cloned());
                        named.extend(type_words(&g.display).into_iter().map(String::from));
                    }
                    impls.retain(|id| k.fns[id].self_ty.as_deref().is_some_and(|t| named.contains(last_seg(t.split('<').next().unwrap_or(t)))));
                };
                // The first `.unwrap()`-like call: a certain `panic`.
                let mut unwrap_at: Option<(String, usize)> = None;
                for (m, line, col, on_self) in &f.method_calls {
                    if PANIC_METHODS.contains(&m.as_str()) && unwrap_at.is_none() {
                        unwrap_at = Some((format!(".{m}()"), *line));
                    }
                    // Covered by the index. A method call it could not resolve (in code `cfg`'d
                    // out for the indexed target, or in a macro) is linked from syntax, as in a
                    // function the index does not cover.
                    // A `for` loop's `into_iter` and `next`: the index has nothing at the `for`.
                    // On a type fnreach works out, that type's methods; a std iterator or
                    // collection does nothing; on anything else, possibly this crate's
                    // iterators (see `NO_ASSUMES`).
                    if f.implicit.contains(&(*line, *col)) {
                        // A loop over a local variable, a parameter or a constant.
                        let local = f.recv_direct.contains(&(*line, *col)) && f.recv_heads.get(&(*line, *col)).is_some_and(|(h, _, _)| h != "self");
                        let loop_impls = |m: &str| {
                            let mut impls = iter_impls(m);
                            match origin((*line, *col)) {
                                Some(gs) if gs.is_empty() => impls.clear(),
                                Some(gs) => named_only(&mut impls, &gs),
                                // Its value was made in this function or passed to it: one of this
                                // crate's iterators only if the function names that type, or a
                                // method it may call does (unless too many could be the one called).
                                None if local || ends_local.get() => {
                                    let mut gs: Vec<String> = vec![];
                                    let mut wide = false;
                                    for (mm, ..) in f.method_calls.iter().filter(|(mm, ..)| mm != "next" && mm != "into_iter") {
                                        match guess.by_name.get(mm.as_str()) {
                                            Some(v) if v.len() > 40 => wide = true,
                                            Some(v) => gs.extend(v.iter().cloned()),
                                            None => {}
                                        }
                                    }
                                    for (segs, _, _) in &f.refs {
                                        let p = guess.r.resolve(&f.module, f.self_ty.as_deref(), segs);
                                        if k.fns.contains_key(&p) {
                                            gs.push(p);
                                        }
                                    }
                                    if !wide {
                                        named_only(&mut impls, &gs);
                                    }
                                }
                                None => {}
                            }
                            impls
                        };
                        let mut ty = f.recv_rtys.get(&(*line, *col)).filter(|_| guess.on).and_then(|t| guess.ty(f, t, 0));
                        // The loop's `next` runs on what `into_iter` returned: for a dependency's
                        // type, the summary has its `next` under the type itself (`deps::into_iter_next`).
                        if let (true, Some(RTy::MRet(inner, im))) = (matches!(ty, Some(Ty::ExtAny(_))), f.recv_rtys.get(&(*line, *col))) {
                            if im == "into_iter" {
                                if let Some(t @ Ty::P { .. }) = guess.ty(f, inner, 0) {
                                    if matches!(&t, Ty::P { path, args } if args.is_empty() && guess.outside(path) && !guess.is_std(path)) {
                                        ty = Some(t);
                                    }
                                }
                            }
                        }
                        match ty {
                            Some(Ty::Iter(_)) => {}
                            Some(t) => match guess.recv_ty(Some(t), m, 0) {
                                Recv::Fns(ts) => site(ts, *line, *col, &mut srcs, How::Exact),
                                Recv::Outside(p, root) => {
                                    let mut found = false;
                                    if let Some(p) = p {
                                        if let Some(fx) = external(&p, &exact_rules, *line, &mut effects, false) {
                                            srcs.push((guard(*line, *col), Src::Fx(fx)));
                                            found = true;
                                        }
                                    }
                                    if let (false, Some(root)) = (found, root) {
                                        for p in guess.methods_in(&root, m) {
                                            if let Some(fx) = external(p, &exact_rules, *line, &mut effects, true) {
                                                srcs.push((guard(*line, *col), Src::Fx(fx)));
                                            }
                                        }
                                    }
                                }
                                Recv::Unknown => site(loop_impls(m), *line, *col, &mut srcs, How::Name),
                            },
                            None => site(loop_impls(m), *line, *col, &mut srcs, How::Name),
                        }
                        continue;
                    }
                    let sym = covered.and_then(|(x, file)| x.ix.at(file, *line, *col, m));
                    if covered.is_some() && sym.is_none() {
                        unresolved.borrow_mut().push(format!("{id}:{line} .{m}()"));
                    }
                    if let (Some((x, file)), Some(sym)) = (covered, sym) {
                        let targets = x.targets(k, sym);
                        if !targets.is_empty() {
                            site(targets, *line, *col, &mut srcs, How::Exact);
                            continue;
                        }
                        let recv = concrete_recv(k, x.ix, f, file, (*line, *col));
                        let p = x.ix.path(sym);
                        if let Some(fx) = p.as_ref().and_then(|p| external(p, rules, *line, &mut effects, false)) {
                            srcs.push((guard(*line, *col), Src::Fx(fx)));
                        } else if let Some(h) = unsummarized(x, sym, ext, *line) {
                            holes.push(h);
                        } else if p.as_ref().is_some_and(|p| p.starts_with("std::io::")) && matches!(x.ix.owner(sym).as_deref(), Some("Read" | "Write")) {
                            // `Read`/`Write` methods: on a file they read or write it.
                            match recv {
                                Some(t) if type_words(t).contains("File") => {
                                    if let Some(fx) = external(&format!("std::fs::File::{m}"), rules, *line, &mut effects, false) {
                                        srcs.push((guard(*line, *col), Src::Fx(fx)));
                                    }
                                }
                                Some(_) => {}
                                // A std reader or writer reads or writes a file, a socket or
                                // the standard streams; this crate's are linked below.
                                // The types it is, by branch: the variable or field, or what
                                // the method that gives it returns.
                                None => {
                                    let write = x.ix.owner(sym).as_deref() == Some("Write");
                                    let (paths, hs) = io_calls(k, &own_io, m, *line, write, io_types(k, x, f, file, (*line, *col)));
                                    for (p, maybe) in paths {
                                        if let Some(fx) = external(&p, rules, *line, &mut effects, maybe) {
                                            srcs.push((guard(*line, *col), Src::Fx(fx)));
                                        }
                                    }
                                    if io_param(k, &guess, f, m, *line, *col).is_none() {
                                        holes.extend(hs);
                                    }
                                }
                            }
                        }
                        // A method of a trait from elsewhere may run this crate's implementations.
                        let (mut impls, how) = trait_impl_targets(k, &impls_of, x.ix, sym, recv);
                        if how == How::Impl {
                            // A value returned by this crate's function (`ws.members().map(..)`)
                            // is one of the types that function or this one names; a std
                            // collection's iterator is none of them.
                            if ITER_TRAITS.contains(&x.ix.owner(sym).as_deref().unwrap_or("")) {
                                match origin((*line, *col)) {
                                    Some(gs) if gs.is_empty() => impls.clear(),
                                    Some(gs) => named_only(&mut impls, &gs),
                                    None => {}
                                }
                            }
                        }
                        site(impls, *line, *col, &mut srcs, how);
                        continue;
                    }
                    // A method of a trait of this crate that nothing in it implements: the
                    // code that runs is the caller's.
                    if let Some((t, private)) = guess.open_trait(f, m, *line, *col) {
                        holes.push(Hole {
                            line: *line,
                            what: if private {
                                format!("`.{m}()` on a `{t}`: {OWN_TRAIT} `{t}::{m}` (the trait is private, so a macro of this crate writes them)")
                            } else {
                                format!("`.{m}()` on a `{t}`: nothing in this crate implements `{t}::{m}`, so it runs code from outside the crate")
                            },
                            name: None,
                            fx: BTreeSet::new(),
                            via: vec![],
                        });
                        continue;
                    }
                    // A std `Read`/`Write` method on what one of the crate's functions returns
                    // behind `dyn` (`self.stderr().write_all(..)`): what the values it returns are.
                    if let Some((write, types)) = f.recv_rtys.get(&(*line, *col)).and_then(|t| guess.io_returned(f, t, m)) {
                        let (paths, hs) = io_calls(k, &own_io, m, *line, write, types);
                        for (p, maybe) in paths {
                            if let Some(fx) = external(&p, rules, *line, &mut effects, maybe) {
                                srcs.push((guard(*line, *col), Src::Fx(fx)));
                            }
                        }
                        holes.extend(hs);
                    }
                    let (targets, (mut path, root), named, mut known) = guess.method_targets(f, m, *line, *col, *on_self, true);
                    // `p.is_file()` on a value whose type is not known: only a path has a method
                    // of that name, if this crate has none.
                    if !known && targets.is_empty() && PATH_ONLY_METHODS.contains(&m.as_str()) {
                        path = Some(format!("std::path::Path::{m}"));
                        known = true;
                    }
                    if !known {
                        holes.push(Hole { line: *line, what: format!("`.{m}()` on a value whose type is not known"), name: Some(m.clone()), fx: BTreeSet::new(), via: vec![] });
                    } else if path.is_none() && root.is_none() && targets.is_empty() && !PURE_TRAIT_METHODS.contains(&m.as_str()) {
                        // Of a type from outside the crate (what a std or library call
                        // returned): none of this crate's methods of that name.
                        holes.push(Hole {
                            line: *line,
                            what: format!("`.{m}()` on a value of a type from outside this crate that fnreach could not name"),
                            name: Some(format!("ext:{m}")),
                            fx: BTreeSet::new(),
                            via: vec![],
                        });
                    }
                    let mut found = false;
                    if let Some(p) = path {
                        if let Some(fx) = external(&p, &exact_rules, *line, &mut effects, false) {
                            srcs.push((guard(*line, *col), Src::Fx(fx)));
                            found = true;
                        }
                    }
                    // The type is not known, or its path is not the one the summary has (a
                    // re-export): the dependency's methods of that name.
                    if let (false, Some(root)) = (found, root) {
                        for p in guess.methods_in(&root, m) {
                            if let Some(fx) = external(p, &exact_rules, *line, &mut effects, true) {
                                srcs.push((guard(*line, *col), Src::Fx(fx)));
                            }
                        }
                    }
                    site(targets, *line, *col, &mut srcs, if named { How::Name } else { How::Exact });
                }
                if let Some(line) = lib_call.get() {
                    let mut back: Vec<String> = f
                        .structs
                        .iter()
                        .flat_map(|s| callbacks.get(s.as_str()).into_iter().flatten())
                        .filter(|t| *t != id && k.fns[*t].owner.is_none())
                        .cloned()
                        .collect();
                    back.sort();
                    back.dedup();
                    site(back, line, 0, &mut srcs, How::Impl);
                }
                if let Some((source, line)) = unwrap_at {
                    // Certain, even if a call into another crate made `panic` only possible.
                    if unsure_direct.remove("panic") || !effects.contains_key("panic") {
                        effects.insert("panic".into(), Reason::Direct { source, line });
                    }
                }
                (sites, effects, unsure_direct, srcs, at, holes, ext_unknown)
            })
            .collect();
        let io = io_params(k, &guess, &ids, &links, &ext_calls.borrow(), ext);
        io_handed(k, &guess, &ids, &mut links, &io, &ext_calls.borrow(), ext, &exact_rules, &own_io);
        *io_out.borrow_mut() = io;
        let stored_calls = stored_closure_calls(k, &guess, &ids, &links);
        (links, stored_calls, ext_sites.into_inner())
    };
    let unresolved = unresolved.into_inner();
    if !unresolved.is_empty() {
        k.warnings.push(format!(
            "scip: {} method calls in indexed functions were not resolved by rust-analyzer; they are linked from syntax",
            unresolved.len()
        ));
        if std::env::var_os("LOD_DEBUG_UNRESOLVED").is_some() {
            for u in &unresolved {
                eprintln!("unresolved: {u}");
            }
        }
    }

    // Declared types of method receivers, for telling apart the targets of a call with several.
    if let Some(x) = &exact {
        let mut found: Vec<(String, usize, (String, String, String))> = vec![];
        for (id, f) in &k.fns {
            let Some(&file) = x.covered.get(id) else { continue };
            for (m, line, col, _) in &f.method_calls {
                let Some((h, hl, hc)) = f.recv_heads.get(&(*line, *col)) else { continue };
                if let Some(d) = x.ix.decl(file, *hl, *hc, h) {
                    found.push((id.clone(), *line, (m.clone(), h.clone(), d.to_string())));
                }
            }
        }
        for (id, line, t) in found {
            k.fns.get_mut(&id).unwrap().recv_types.entry(line).or_default().push(t);
        }
    }

    // `Drop` edges: a function that gets a value of a type with a `Drop` impl from a call
    // may drop it (on an early return, say), which runs the impl. Whether it does depends on
    // where the value goes, so these edges only give possible effects.
    let mut drop_of: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for f in k.fns.values() {
        let is_drop = f.trait_impl.as_deref().is_some_and(|t| last_seg(t.split('<').next().unwrap_or(t)) == "Drop");
        if let (true, Some(ty)) = (is_drop, &f.self_ty) {
            if last_seg(&f.name) == "drop" {
                drop_of.entry(ty.clone()).or_default().push(f.id.clone());
            }
        }
    }
    // A value's fields are dropped with it: a struct that holds a `TempPath` runs `TempPath`'s
    // `drop` when it goes, with or without a `Drop` impl of its own.
    for _ in 0..4 {
        let mut add: Vec<(String, String)> = vec![];
        for (st, tys) in k.modules.values().flat_map(|m| &m.owns) {
            for d in tys.iter().filter(|t| *t != st).flat_map(|t| drop_of.get(t).into_iter().flatten()) {
                if !drop_of.get(st).is_some_and(|v| v.contains(d)) && !add.iter().any(|(s, x)| s == st && x == d) {
                    add.push((st.clone(), d.clone()));
                }
            }
        }
        if add.is_empty() {
            break;
        }
        for (st, d) in add {
            drop_of.entry(st).or_default().push(d);
        }
    }
    let mut sites: BTreeMap<String, Vec<Site>> = BTreeMap::new();
    let mut srcs: BTreeMap<String, Vec<(Guard, Src)>> = BTreeMap::new();
    let mut unsure_direct: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut unknown: BTreeMap<String, EffectMap> = BTreeMap::new();
    // Field name -> (something other than a parameter is put there, the functions that put
    // a parameter of theirs there). A function value in a field that only parameters go into
    // is code of the crate's user: like a closure parameter, counted where it is written.
    // By field name: (the struct, when known; the kind of value; the function that puts it).
    let self_of = |g: &Func| -> Option<String> {
        let o = g.owner.as_deref().and_then(|o| k.fns.get(o)).unwrap_or(g);
        o.self_ty.as_deref().map(|s| short_ty(s).to_string())
    };
    let named = |g: &Func, st: &str| -> Option<String> {
        match st {
            "*" => None,
            "Self" => self_of(g),
            s => Some(s.to_string()),
        }
    };
    let mut puts: BTreeMap<String, Vec<(Option<String>, u8, String)>> = BTreeMap::new();
    for g in k.fns.values() {
        for (st, fld, kind) in &g.field_stores {
            puts.entry(fld.clone()).or_default().push((named(g, st), *kind, g.owner.clone().unwrap_or_else(|| g.id.clone())));
        }
    }
    let put_in = |st: Option<&str>, fld: &str| -> Vec<&(Option<String>, u8, String)> {
        // A struct whose name is not known on one side: any of that field name.
        let Some(all) = puts.get(fld) else { return vec![] };
        let mine: Vec<&(Option<String>, u8, String)> = all.iter().filter(|(s, _, _)| s.as_deref().zip(st).is_none_or(|(a, b)| a == b)).collect();
        // A copy of the field of that name of another struct (a builder's, in `build`): what is
        // put in that one counts.
        if mine.iter().any(|(_, kind, _)| *kind == 2) {
            return all.iter().collect();
        }
        mine
    };
    let handed_in = |st: Option<&str>, fld: &str| -> Option<Vec<String>> {
        let mine = put_in(st, fld);
        if mine.iter().any(|(_, kind, _)| *kind >= 3) {
            return None;
        }
        let by: BTreeSet<String> = mine.iter().filter(|(_, kind, _)| *kind == 1).map(|(_, _, p)| p.clone()).collect();
        (!by.is_empty()).then(|| by.into_iter().collect())
    };
    // Each function's field calls, with the struct named: the map above is borrowed from `k`.
    let field_calls: BTreeMap<String, Vec<(Option<String>, String, usize)>> = ids
        .iter()
        .map(|id| (id.clone(), k.fns[id].field_calls.iter().map(|(st, fld, line)| (named(&k.fns[id], st), fld.clone(), *line)).collect()))
        .collect();
    let self_tys: BTreeMap<String, Option<String>> = ids.iter().map(|id| (id.clone(), self_of(&k.fns[id]))).collect();
    // The functions this crate keeps as values (`"new" => new::exec`), by how many arguments a
    // call of one passes (the receiver counted): what a call of a function value fnreach could
    // not trace may run.
    // By argument count, then by signature (the types, not the names): the functions of
    // this crate kept as values.
    let mut kept: BTreeMap<usize, BTreeMap<String, BTreeSet<String>>> = BTreeMap::new();
    let mut kept_by_params: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for l in &links {
        for (targets, _, hop, _) in &l.0 {
            if *hop == Hop::Value {
                for t in targets {
                    let g = &k.fns[t];
                    // Not an `extern "C" fn`: one kept as a value is a callback for C code.
                    if let Some(n) = g.n_params.filter(|_| !for_c(g)) {
                        let (params, ret) = sig_shape(&g.sig_norm);
                        kept_by_params.entry(params.clone()).or_default().insert(t.clone());
                        kept.entry(n + g.is_method as usize).or_default().entry(format!("{params} {ret}")).or_default().insert(t.clone());
                    }
                }
            }
        }
    }
    // A call is linked only when they all have one signature: kept functions of different
    // types (a table of callbacks) are not what one call runs.
    let kept: BTreeMap<usize, BTreeSet<String>> = kept.into_iter().filter(|(_, by)| by.len() == 1).map(|(n, by)| (n, by.into_values().next().unwrap())).collect();
    // By function and line: the kept functions a call of a value there can run, and the
    // condition the call is under.
    let mut ptr_at: BTreeMap<String, BTreeMap<usize, (Vec<String>, Guard)>> = BTreeMap::new();
    for id in &ids {
        let f = &k.fns[id];
        for (line, n) in &f.ptr_calls {
            let e = ptr_at.entry(id.clone()).or_default().entry(*line).or_insert_with(|| {
                (vec![], f.guards.range((*line, 0)..(*line + 1, 0)).next().map(|(_, g)| g.clone()).unwrap_or_default())
            });
            for t in kept.get(n).into_iter().flatten() {
                if t != id && !e.0.contains(t) {
                    e.0.push(t.clone());
                }
            }
        }
    }
    // Fields declared to hold a closure (`Box<dyn Fn()>`, a type parameter `F: Fn`): a call
    // through one may run any closure, not only a function kept as a value.
    fn fn_trait(t: &DTy) -> bool {
        match t {
            DTy::Dyn { segs, .. } => segs.last().is_some_and(|l| l.starts_with("Fn")),
            DTy::Path { args, .. } => args.iter().flatten().any(fn_trait),
        }
    }
    let closure_fields: BTreeSet<(String, String)> = k
        .modules
        .values()
        .flat_map(|m| m.fields.iter().filter(|(_, t)| fn_trait(t)).map(|(sf, _)| sf.clone()).chain(m.param_fields.iter().cloned()))
        .collect();
    let closure_field = |st: Option<&str>, fld: &str| closure_fields.iter().any(|(s, f)| f == fld && st.is_none_or(|st| st == s));
    // The types a field declared as a function pointer takes (through a `type` alias too),
    // when every struct with a field of that name that says agrees.
    let fn_aliases: BTreeMap<&str, &str> = k.modules.values().flat_map(|m| m.fn_aliases.iter().map(|(a, s)| (a.as_str(), s.as_str()))).collect();
    let fn_field = |st: Option<&str>, fld: &str| -> Option<String> {
        let mut found: BTreeSet<&str> = BTreeSet::new();
        for m in k.modules.values() {
            for ((s, f), shape) in &m.fn_tys {
                if f == fld && st.is_none_or(|st| st == s) {
                    match shape.strip_prefix('=') {
                        Some(a) => found.extend(fn_aliases.get(a)),
                        None => {
                            found.insert(shape);
                        }
                    }
                }
            }
        }
        (found.len() == 1).then(|| found.into_iter().next().unwrap().to_string())
    };
    // The kept functions a call through such a field can run.
    let declared = |field: Option<(Option<&str>, &str)>, id: &str| -> Option<Vec<String>> {
        let (st, fld) = field?;
        let shape = fn_field(st, fld)?;
        let t: Vec<String> = kept_by_params.get(&shape)?.iter().filter(|t| *t != id).cloned().collect();
        (!t.is_empty()).then_some(t)
    };
    for (id, (mut s, effects, ud, mut sr, _, holes, ext_unknown)) in ids.iter().zip(links) {
        // A call of a function value: to the kept functions it can be, else a hole. Not
        // through a field declared to hold a closure.
        let ptrs = ptr_at.remove(id).unwrap_or_default();
        let ptr_site = |line: usize, field: Option<(Option<&str>, &str)>, s: &mut Vec<Site>, sr: &mut Vec<(Guard, Src)>| -> bool {
            // A field declared as a function pointer: the kept functions of that type.
            if let Some(t) = declared(field, id) {
                let g = k.fns[id].guards.range((line, 0)..(line + 1, 0)).next().map(|(_, g)| g.clone()).unwrap_or_default();
                sr.push((g, Src::Site(s.len())));
                s.push((t.clone(), line, Hop::Ptr(t.len()), None));
                return true;
            }
            if field.is_some_and(|(st, f)| closure_field(st, f)) {
                return false;
            }
            let Some((t, g)) = ptrs.get(&line).filter(|(t, _)| !t.is_empty()) else { return false };
            let t = t.clone();
            sr.push((g.clone(), Src::Site(s.len())));
            let n = t.len();
            s.push((t, line, Hop::Ptr(n), None));
            true
        };
        unknown.insert(id.clone(), ext_unknown);
        // The calls of a value from a field that only parameters are put in: position ->
        // the field and the functions that take the value.
        let given_at: BTreeMap<(usize, usize), (String, Vec<String>)> = k.fns[id]
            .fn_calls
            .iter()
            .filter_map(|(t, line, col)| {
                let (base, n) = named_field(t)?;
                let st = if matches!(base, RTy::SelfTy) { self_tys[id].as_deref() } else { None };
                Some(((*line, *col), (n.to_string(), handed_in(st, n)?)))
            })
            .collect();
        // Calls of a closure kept in a field: every closure that may have been put there.
        // In a field that only parameters go into, not the closures written straight into
        // another field of the struct.
        let mut traced: BTreeSet<(usize, usize)> = BTreeSet::new();
        // Fields that, besides the closures followed, get a value fnreach cannot follow (what
        // a call returned): the calls of those are not all known.
        let mut also_made: Vec<(usize, String)> = vec![];
        for (targets, line, col) in stored_calls.get(id).into_iter().flatten() {
            let targets: Vec<String> = if given_at.contains_key(&(*line, *col)) {
                targets.iter().filter(|c| matches!(k.fns[*c].sink, Some(Sink::Call { .. }))).cloned().collect()
            } else {
                targets.clone()
            };
            if targets.is_empty() {
                continue;
            }
            traced.insert((*line, *col));
            if let Some((base, n)) = k.fns[id].fn_calls.iter().find(|(_, l, c)| (l, c) == (line, col)).and_then(|(t, _, _)| named_field(t)) {
                let st = if matches!(base, RTy::SelfTy) { self_tys[id].as_deref() } else { None };
                if put_in(st, n).iter().any(|(_, kind, _)| *kind == 4) {
                    also_made.push((*line, n.to_string()));
                }
            }
            let hop = if targets.len() > 1 { Hop::OneOf(targets.len()) } else { Hop::Call };
            sr.push((k.fns[id].guards.get(&(*line, *col)).cloned().unwrap_or_default(), Src::Site(s.len())));
            s.push((targets, *line, hop, None));
        }
        // Other calls of a value from a field: what was put there is not known. (A value the
        // function is given, such as a closure parameter, is the caller's: its body is linked
        // where it is written.)
        let mut holes = holes;
        for (line, fld) in also_made {
            if ptr_site(line, Some((None, &fld)), &mut s, &mut sr) {
                continue;
            }
            holes.push(Hole {
                line,
                what: format!("a call of a function value kept in the field `{fld}`: besides the closures fnreach followed, the field gets a value it could not trace (what another call returned)"),
                name: None,
                fx: BTreeSet::new(),
                via: vec![],
            });
        }
        let mut given_calls = vec![];
        for (st, fld, line) in &field_calls[id] {
            match handed_in(st.as_deref(), fld) {
                _ if declared(Some((st.as_deref(), fld)), id).is_some() && ptr_site(*line, Some((st.as_deref(), fld)), &mut s, &mut sr) => {}
                Some(by) => given_calls.push((*line, fld.clone(), by)),
                None if ptr_site(*line, Some((st.as_deref(), fld)), &mut s, &mut sr) => {}
                None => holes.push(Hole {
                    line: *line,
                    what: format!("a call of a function value taken out of the field `{fld}` (a closure or function pointer) that fnreach could not trace"),
                    name: None,
                    fx: BTreeSet::new(),
                    via: vec![],
                }),
            }
        }
        for (n, line) in &k.fns[id].value_calls {
            if ptr_site(*line, None, &mut s, &mut sr) {
                continue;
            }
            holes.push(Hole {
                line: *line,
                what: format!("a call of `{n}`, a function value (a closure or function pointer) that another call returned: fnreach could not trace it"),
                name: None,
                fx: BTreeSet::new(),
                via: vec![],
            });
        }
        for (t, line, col) in &k.fns[id].fn_calls {
            if !traced.contains(&(*line, *col)) && field_root(t).is_some() {
                // The struct or enum the field is in, when syntax says: `self.f`, or a value
                // of a declared type (`match function { Function::Binary(f) => f(..) }`).
                let fld = field_root(t).map(|(base, n)| {
                    let st = match base {
                        RTy::SelfTy => self_tys[id].as_deref(),
                        RTy::Decl(DTy::Path { segs, .. }) => segs.last().map(String::as_str),
                        _ => None,
                    };
                    (st, n)
                });
                if declared(fld, id).is_some() && ptr_site(*line, fld, &mut s, &mut sr) {
                    continue;
                }
                if let Some((fld, by)) = given_at.get(&(*line, *col)) {
                    given_calls.push((*line, fld.clone(), by.clone()));
                    continue;
                }
                if ptr_site(*line, fld, &mut s, &mut sr) {
                    continue;
                }
                holes.push(Hole {
                    line: *line,
                    what: "a call of a function value kept in a field (a closure or function pointer) that fnreach could not trace".into(),
                    name: None,
                    fx: BTreeSet::new(),
                    via: vec![],
                });
            }
        }
        k.fns.get_mut(id).unwrap().holes = holes;
        k.fns.get_mut(id).unwrap().given_calls = given_calls;
        let f = k.fns.get_mut(id).unwrap();
        f.ext_sites = ext_sites.remove(id).unwrap_or_default();
        f.ext_calls = ext_calls.borrow_mut().remove(id).unwrap_or_default().into_iter().collect();
        f.io_params = io_out.borrow_mut().remove(id).unwrap_or_default().into_iter().collect();
        f.callees = BTreeMap::new();
        srcs.insert(id.clone(), sr);
        for (targets, line, _, _) in &s {
            for t in targets {
                f.callees.entry(t.clone()).or_insert(*line);
            }
        }
        f.effects = effects;
        sites.insert(id.clone(), s);
        unsure_direct.insert(id.clone(), ud);
    }
    for id in &ids {
        let mut drops: Vec<Site> = vec![];
        let f = &k.fns[id];
        // A method that takes `self` by value drops it (and its fields) when it ends, unless it
        // returns it (a builder's setter) or forgets it.
        let by_value = ["(self)", "(self,", "(mut self)", "(mut self,"].iter().any(|p| f.display.contains(p));
        if let (true, Some(st)) = (by_value, f.self_ty.as_deref()) {
            let st = short_ty(st);
            let kept = f.ret_types.iter().any(|t| t == st)
                || f.refs.iter().any(|(s, _, _)| s.last().is_some_and(|l| l == "forget" || l == "ManuallyDrop"));
            if !kept && last_seg(&f.name) != "drop" {
                for d in drop_of.get(st).into_iter().flatten().filter(|d| *d != id) {
                    drops.push((vec![d.clone()], f.end_line, Hop::Drop, None));
                }
            }
        }
        for (targets, line, _, _) in &sites[id] {
            // A closure's last expression is what it returns (`|path| dir::create(path)`).
            if f.owner.is_some() && *line + 1 >= f.end_line {
                continue;
            }
            for t in targets {
                // A value this function returns is its caller's to drop.
                for ty in k.fns[t].ret_types.iter().filter(|ty| !f.ret_types.contains(ty)) {
                    for d in drop_of.get(ty).into_iter().flatten() {
                        if d != id && !drops.iter().any(|(x, _, _, _)| x[0] == *d) {
                            drops.push((vec![d.clone()], *line, Hop::Drop, None));
                        }
                    }
                }
            }
        }
        let n = sites[id].len();
        srcs.get_mut(id).unwrap().extend((n..n + drops.len()).map(|i| (vec![], Src::Site(i))));
        sites.get_mut(id).unwrap().extend(drops);
    }
    for id in &ids {
        let mut under: Vec<Guard> = vec![vec![]; sites[id].len()];
        for (g, src) in &srcs[id] {
            if let Src::Site(i) = src {
                under[*i] = g.clone();
            }
        }
        let f = k.fns.get_mut(id).unwrap();
        f.calls = sites[id].iter().flat_map(|(t, line, hop, _)| t.iter().map(move |x| (x.clone(), *line, *hop))).collect();
        f.call_sites = sites[id].iter().zip(under).map(|((t, line, _, args), g)| (t.clone(), *line, g, args.clone())).collect();
    }

    // Propagate effects along the call graph until nothing changes: first the certain ones
    // (through calls with one target, and calls where every target has the effect), then
    // everything else, which is only possible.
    let mut sure: BTreeMap<String, BTreeSet<String>> = ids
        .iter()
        .map(|id| (id.clone(), k.fns[id].effects.keys().filter(|e| !unsure_direct[id].contains(*e)).cloned().collect()))
        .collect();
    // Calls of a closure made at the call's line that runs only if what it is passed to calls
    // it (or when a value it is stored in does): only possible steps.
    let mut later: HashSet<(String, usize, String)> = HashSet::new();
    for id in &ids {
        for (targets, line, _, _) in &sites[id] {
            for t in targets {
                let g = &k.fns[t];
                let note = crate::check::call_note(k, id, *line, t);
                if g.owner.is_some() && g.line == *line && crate::check::runs_later(&note)  {
                    later.insert((id.clone(), *line, t.clone()));
                }
            }
        }
    }
    loop {
        let mut changed = false;
        for id in &ids {
            for (targets, line, hop, consts) in &sites[id] {
                let has = |t: &String, e: &String| sure[t].contains(e) && allowed(k, &sites, &srcs, t, consts, e);
                let add: Vec<(String, String)> = match hop {
                    Hop::Drop | Hop::Name(_) | Hop::Impl(_) | Hop::Value => continue,
                    Hop::Call | Hop::OneOf(_) | Hop::Ptr(_) if targets.iter().any(|t| later.contains(&(id.clone(), *line, t.clone()))) => continue,
                    Hop::Call | Hop::OneOf(_) | Hop::Ptr(_) => sure[&targets[0]]
                        .iter()
                        .filter(|e| targets.iter().all(|t| has(t, e)))
                        .map(|e| (e.clone(), targets[0].clone()))
                        .collect(),
                };
                for (e, callee) in add {
                    if sure[id].contains(&e) {
                        continue;
                    }
                    sure.get_mut(id).unwrap().insert(e.clone());
                    let f = k.fns.get_mut(id).unwrap();
                    // A certain witness replaces a direct one that was only possible.
                    f.effects.insert(e, Reason::Via { callee, line: *line, hop: *hop });
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    loop {
        let mut changed = false;
        for id in &ids {
            for (targets, line, hop, consts) in &sites[id] {
                // A function kept as a value does what it does where that value is called. But
                // an `extern "C" fn` is handed to C code, whose calls are not seen: possible here.
                if *hop == Hop::Value && !targets.iter().any(|t| for_c(&k.fns[t])) {
                    continue;
                }
                for t in targets {
                    let ce: Vec<String> =
                        k.fns[t].effects.keys().filter(|e| allowed(k, &sites, &srcs, t, consts, e)).cloned().collect();
                    let f = k.fns.get_mut(id).unwrap();
                    for e in ce {
                        if !f.effects.contains_key(&e) {
                            f.effects.insert(e, Reason::Via { callee: t.clone(), line: *line, hop: *hop });
                            changed = true;
                        }
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    for id in &ids {
        let f = k.fns.get_mut(id).unwrap();
        f.unsure = f.effects.keys().filter(|e| !sure[id].contains(*e)).cloned().collect();
    }

    // The witness of each effect: the best chain, not the first one found. Certain before
    // possible, then fewer calls under a condition on the way, then shorter. Each step's score
    // is below the one before it, so a chain of witnesses never loops.
    {
        type Score = (bool, usize, usize);
        let cond_lines: HashMap<&str, BTreeSet<usize>> = ids
            .iter()
            .map(|id| {
                let f = &k.fns[id];
                (id.as_str(), f.conds.keys().chain(f.guards.keys()).map(|(l, _)| *l).collect())
            })
            .collect();
        let mut best: HashMap<(String, String), (Score, Reason)> = HashMap::new();
        for id in &ids {
            let f = &k.fns[id];
            let cl = &cond_lines[id.as_str()];
            // What this function's own code does: macros and `unsafe`, and each call into
            // another crate or matched by a rule.
            for (e, source, line) in &f.direct {
                let s = (false, cl.contains(line) as usize, 1);
                let key = (id.clone(), e.clone());
                if f.effects.contains_key(e) && best.get(&key).is_none_or(|(b, _)| s < *b) {
                    best.insert(key, (s, Reason::Direct { source: source.clone(), line: *line }));
                }
            }
            for (e, p, line, unsure, chain) in &f.ext_sites {
                if !f.effects.contains_key(e) || chain.starts_with(PLACE_ONLY) {
                    continue;
                }
                let hops = if chain.is_empty() { 1 } else { 2 + chain.matches(" -> ").count() };
                // A closure in the dependency's chain that runs only if what it is passed to
                // calls it: as uncertain as one here.
                let later = crate::check::runs_later(chain);
                let s = (*unsure || later, cl.contains(line) as usize + chain.matches("(under ").count(), hops);
                let r = if chain.is_empty() {
                    Reason::Direct { source: p.clone(), line: *line }
                } else {
                    Reason::Extern { path: p.clone(), line: *line, chain: chain.clone() }
                };
                let key = (id.clone(), e.clone());
                if best.get(&key).is_none_or(|(b, _)| s < *b) {
                    best.insert(key, (s, r));
                }
            }
        }
        loop {
            let mut changed = false;
            for id in &ids {
                let cl = &cond_lines[id.as_str()];
                for (targets, line, hop, consts) in &sites[id] {
                    if *hop == Hop::Value && !targets.iter().any(|t| for_c(&k.fns[t])) {
                        continue;
                    }
                    for t in targets {
                        for e in k.fns[t].effects.keys() {
                            if !k.fns[id].effects.contains_key(e) {
                                continue;
                            }
                            let Some(ts) = best.get(&(t.clone(), e.clone())).map(|(s, _)| *s) else { continue };
                            if !allowed(k, &sites, &srcs, t, consts, e) {
                                continue;
                            }
                            // A closure made here that runs only if what it is passed to calls it.
                            let later = later.contains(&(id.clone(), *line, t.clone()));
                            let certain = matches!(hop, Hop::Call | Hop::OneOf(_) | Hop::Ptr(_))
                                && !later
                                && !ts.0
                                && targets.iter().all(|x| sure[x].contains(e));
                            let s = (!certain, ts.1 + cl.contains(line) as usize, ts.2 + 1);
                            let key = (id.clone(), e.clone());
                            if best.get(&key).is_none_or(|(b, _)| s < *b) {
                                best.insert(key, (s, Reason::Via { callee: t.clone(), line: *line, hop: *hop }));
                                changed = true;
                            }
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        for ((id, e), (_, r)) in best {
            if let Some(slot) = k.fns.get_mut(&id).unwrap().effects.get_mut(&e) {
                *slot = r;
            }
        }
    }

    // Effects that calls fnreach cannot follow (`Hole`s) might have: whatever some function of
    // the name called can do, or anything when the name is not known.
    let mut all_fx: BTreeSet<String> =
        exact_rules.iter().chain(&name_rules).flat_map(|(_, e)| e.split('+')).filter(|e| !e.is_empty()).map(str::to_string).collect();
    all_fx.extend(["panic".to_string(), "unsafe".to_string()]);
    let mut name_fx: HashMap<String, BTreeSet<String>> = HashMap::new();
    // The same without this crate's methods: for a value of a type from outside it.
    let mut ext_fx: HashMap<String, BTreeSet<String>> = HashMap::new();
    // Holes with a name are method calls: what methods of that name can do.
    for f in k.fns.values().filter(|f| f.self_ty.is_some()) {
        name_fx.entry(last_seg(&f.name).to_string()).or_default().extend(f.effects.keys().cloned());
    }
    let is_method = |p: &str| {
        let segs: Vec<&str> = p.split("::").collect();
        segs.len() >= 2 && segs[segs.len() - 2].starts_with(|c: char| c.is_ascii_uppercase())
    };
    let scope: Option<BTreeSet<&str>> = ext.get(crate::deps::SCOPE).map(|v| v.iter().map(|(n, _, _)| n.as_str()).collect());
    let in_scope = |p: &str| scope.as_ref().is_none_or(|s| s.contains(p.split("::").next().unwrap_or(p)));
    // What they are shown to do, not what they might do through calls of their own that
    // fnreach cannot follow: else one unresolved `.get()` in a map makes every `.get()` anywhere
    // "anything" (see `NO_ASSUMES`).
    let debug_name = std::env::var("FNREACH_DEBUG_NAME").ok();
    for (p, fx) in ext.iter().filter(|(p, _)| !p.contains(' ') && is_method(p) && in_scope(p)) {
        if debug_name.as_deref() == Some(last_seg(p)) {
            eprintln!("name_fx {p}: {:?}", fx.iter().map(|(e, _, _)| e.as_str()).collect::<Vec<_>>());
        }
        // On a value of unknown type, `.clone()` or `.iter()` is not some dependency's method
        // of that name that reads a socket: those of this crate and of std count.
        if !PLAIN_METHODS.contains(&last_seg(p)) {
            name_fx.entry(last_seg(p).to_string()).or_default().extend(fx.iter().filter(|(e, _, _)| !e.starts_with('?')).map(|(e, _, _)| e.clone()));
        }
        ext_fx.entry(last_seg(p).to_string()).or_default().extend(fx.iter().filter(|(e, _, _)| !e.starts_with('?')).map(|(e, _, _)| e.clone()));
    }
    // Methods of std types with an effect (`Command::output`), but not the modes set on an
    // `OpenOptions`, which do nothing until it opens a file.
    for (p, e) in exact_rules.iter().chain(&name_rules) {
        let segs: Vec<&str> = p.split("::").collect();
        let method = segs.len() >= 3 && segs[segs.len() - 2].starts_with(|c: char| c.is_ascii_uppercase());
        if method && !e.is_empty() && !p.starts_with("std::fs::OpenOptions") {
            name_fx.entry(segs[segs.len() - 1].to_string()).or_default().insert(e.clone());
            ext_fx.entry(segs[segs.len() - 1].to_string()).or_default().insert(e.clone());
        }
    }
    // In a dependency, a function value fnreach cannot trace is code of that crate or of the
    // crates under it (a closure its caller passes counts where it is written): it does at
    // most what some function there does, or what another call fnreach cannot follow could.
    let traced_here = |h: &Hole| h.name.is_none() && (h.what.starts_with("a call of") || h.what.contains(OWN_TRAIT));
    let capped: Option<BTreeSet<String>> = scope.as_ref().map(|_| {
        let mut cap: BTreeSet<String> = ["panic".to_string(), "unsafe".to_string()].into();
        for f in k.fns.values() {
            cap.extend(f.effects.keys().cloned());
            for h in f.holes.iter().filter(|h| !traced_here(h)) {
                if !h.fx.is_empty() {
                    cap.extend(h.fx.iter().cloned());
                    continue;
                }
                match &h.name {
                    Some(n) => {
                        let fx = match n.strip_prefix("ext:") {
                            Some(m) => ext_fx.get(m),
                            None => name_fx.get(n),
                        };
                        cap.extend(fx.into_iter().flatten().cloned());
                    }
                    None => cap.extend(all_fx.iter().cloned()),
                }
            }
        }
        for (_, fx) in ext.iter().filter(|(p, _)| !p.contains(' ') && in_scope(p)) {
            cap.extend(fx.iter().map(|(e, _, _)| e.trim_start_matches('?').to_string()));
        }
        for u in unknown.values() {
            cap.extend(u.keys().filter(|e| !e.contains('@')).cloned());
        }
        if std::env::var("FNREACH_DEBUG_CAP").is_ok() {
            let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
            for f in k.fns.values() {
                for h in f.holes.iter().filter(|h| !traced_here(h) && h.fx.is_empty() && h.name.is_none()) {
                    *kinds.entry(format!("{} @ {}:{}", h.what.chars().take(110).collect::<String>(), f.file.display(), h.line)).or_default() += 1;
                }
            }
            eprintln!("CAP {:?} fns={} cap={:?}", k.fns.values().next().map(|f| f.file.display().to_string()), k.fns.len(), all_fx.intersection(&cap).collect::<Vec<_>>());
            for (w, n) in kinds.iter().take(12) {
                eprintln!("   open {n}x {w}");
            }
        }
        all_fx.intersection(&cap).cloned().collect()
    });
    for id in &ids {
        let u = unknown.get_mut(id).unwrap();
        for h in k.fns.get_mut(id).unwrap().holes.iter_mut() {
            if h.fx.is_empty() {
                h.fx = match &h.name {
                    Some(n) => match n.strip_prefix("ext:") {
                        Some(m) => ext_fx.get(m).cloned().unwrap_or_default(),
                        None => name_fx.get(n).cloned().unwrap_or_default(),
                    },
                    None if traced_here(h) => capped.clone().unwrap_or_else(|| all_fx.clone()),
                    None => all_fx.clone(),
                };
            }
            for e in &h.fx {
                let key = if h.via.is_empty() { e.clone() } else { format!("{e}@{}", h.via.join("|")) };
                u.entry(key).or_insert(Reason::Direct { source: h.what.clone(), line: h.line });
            }
        }
    }
    if std::env::var_os("FNREACH_DEBUG_HOLES").is_some() && scip.is_some() {
        let mut kinds: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        for f in k.fns.values() {
            for h in &f.holes {
                let kind = match h.what.split_once("`, in `") {
                    Some((_, r)) => format!("no summary: {}", r.split('`').next().unwrap_or("")),
                    None => h.what.split(['`', ',']).filter(|s| !s.is_empty()).last().unwrap_or("").trim().to_string(),
                };
                let e = kinds.entry(kind).or_default();
                e.0 += 1;
                e.1 += !h.fx.is_empty() as usize;
            }
        }
        for (kind, (n, live)) in &kinds {
            eprintln!("holes: {n:>6} ({live:>6} could do something)  {kind}");
        }
        if std::env::var_os("FNREACH_DEBUG_HOLES").is_some_and(|v| v == "2") {
            for f in k.fns.values() {
                for h in &f.holes {
                    eprintln!("hole {}:{} {}", f.id, h.line, h.what);
                }
            }
        }
        let mut names: BTreeMap<&str, usize> = BTreeMap::new();
        for f in k.fns.values() {
            for h in f.holes.iter().filter(|h| !h.fx.is_empty()) {
                *names.entry(h.name.as_deref().unwrap_or("-")).or_default() += 1;
            }
        }
        let mut v: Vec<_> = names.into_iter().collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.1));
        eprintln!("holes by name: {:?}", &v[..v.len().min(40)]);
    }
    loop {
        let mut changed = false;
        for id in &ids {
            for (targets, line, hop, _) in &sites[id] {
                if *hop == Hop::Value && !targets.iter().any(|t| for_c(&k.fns[t])) {
                    continue;
                }
                for t in targets {
                    let new: Vec<String> = unknown[t].keys().filter(|e| !unknown[id].contains_key(*e)).cloned().collect();
                    for e in new {
                        unknown.get_mut(id).unwrap().insert(e, Reason::Via { callee: t.clone(), line: *line, hop: *hop });
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    // Holes on a value handed in through a function (`Hole::via`) count once something calls
    // one of those functions, here or (`calls P` in a summary) in a dependency. Until then
    // their effects are kept as `e@P|Q`, for the summary.
    let called = called_ext.into_inner();
    let has_callers: BTreeSet<&str> = ids
        .iter()
        .flat_map(|id| sites[id].iter().flat_map(move |(ts, ..)| ts.iter().filter(move |t| *t != id).map(String::as_str)))
        .collect();
    let waits: BTreeSet<String> = unknown
        .values()
        .flat_map(|u| u.keys().filter_map(|e| e.split_once('@')).flat_map(|(_, ps)| ps.split('|').map(String::from)))
        .collect();
    let active: BTreeSet<String> = waits
        .into_iter()
        .filter(|p| if k.fns.contains_key(p) { has_callers.contains(p.as_str()) } else { called.contains(p) || ext.contains_key(&format!("calls {p}")) })
        .collect();
    let activated: BTreeSet<String> = active.iter().filter(|p| !k.fns.contains_key(*p) && called.contains(*p)).cloned().collect();
    k.activated = activated;
    for u in unknown.values_mut() {
        let on: Vec<String> = u
            .keys()
            .filter(|e| e.split_once('@').is_some_and(|(_, ps)| ps.split('|').any(|p| active.contains(p))))
            .cloned()
            .collect();
        for key in on {
            let r = u.remove(&key).unwrap();
            u.entry(key.split_once('@').unwrap().0.to_string()).or_insert(r);
        }
    }
    for id in &ids {
        for h in k.fns.get_mut(id).unwrap().holes.iter_mut() {
            if h.via.iter().any(|p| active.contains(p)) {
                h.via.clear();
            }
        }
    }
    for id in &ids {
        let f = k.fns.get_mut(id).unwrap();
        let mut u = unknown.remove(id).unwrap_or_default();
        u.retain(|e, _| !f.effects.contains_key(e));
        f.unknown = u;
    }
    if std::env::var_os("FNREACH_DEBUG_HOLES").is_some() && scip.is_some() {
        for e in ["process", "net", "fs.write", "fs.read", "env"] {
            let named = k.fns.values().filter(|f| f.owner.is_none());
            let (mut yes, mut maybe, mut unk, mut no) = (0, 0, 0, 0);
            for f in named {
                if f.effects.contains_key(e) {
                    if f.unsure.contains(e) { maybe += 1 } else { yes += 1 }
                } else if f.unknown.contains_key(e) {
                    unk += 1
                } else {
                    no += 1
                }
            }
            eprintln!("answers {e:<9} yes {yes:>5}  maybe {maybe:>5}  unknown {unk:>5}  no {no:>5}");
            let mut ends: BTreeMap<String, usize> = BTreeMap::new();
            for f in k.fns.values().filter(|f| f.owner.is_none() && f.unknown.contains_key(e)) {
                let steps = crate::check::unknown_steps(k, &f.id, e);
                let last = steps.last().map(|(h, _)| h.split(" at ").next().unwrap_or(h).to_string()).unwrap_or_default();
                *ends.entry(last).or_default() += 1;
            }
            let mut v: Vec<_> = ends.into_iter().collect();
            v.sort_by_key(|x| std::cmp::Reverse(x.1));
            for (s, n) in v.iter().take(12) {
                eprintln!("    {n:>5}  {}", s.chars().take(200).collect::<String>());
            }
        }
    }

    if k.modules.contains_key("crate") {
        rollup(k, "crate");
    }
}

/// For a call the index resolves to a method of a trait from another crate (`Hash::hash`,
/// `Write::write_all`): this crate's implementations it may run (every method of the trait's
/// impls, for a provided method that none overrides). With the declared type of the receiver,
/// those of that type, exactly; otherwise all of them, as possible targets only.
fn trait_impl_targets(
    k: &Crate,
    impls_of: &HashMap<String, Vec<String>>,
    ix: &scip::Index,
    sym: scip::Sym,
    recv: Option<&str>,
) -> (Vec<String>, How) {
    let s = ix.symbol(sym);
    if !s.ends_with(").") || s.contains("impl#") || !ix.defs(sym).is_empty() {
        return (vec![], How::Exact);
    }
    let Some(all) = ix.owner(sym).and_then(|t| impls_of.get(&t)) else { return (vec![], How::Exact) };
    let m = ix.name(sym);
    let named: Vec<String> = all.iter().filter(|id| last_seg(&k.fns[*id].name) == m).cloned().collect();
    let out = if named.is_empty() { all.clone() } else { named };
    if let Some(d) = recv {
        let words = type_words(d);
        let typed: Vec<String> = out
            .iter()
            .filter(|id| k.fns[*id].self_ty.as_deref().is_some_and(|t| words.contains(last_seg(t.split('<').next().unwrap_or(t)))))
            .cloned()
            .collect();
        // A concrete type that none of them is for: none of them runs.
        return (typed, How::Exact);
    }
    (out, How::Impl)
}

/// The names in a declared type (`w: &mut BufWriter<File>` -> `w`, `mut`, `BufWriter`, `File`).
fn type_words(d: &str) -> BTreeSet<&str> {
    d.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).collect()
}

/// What a reader or writer of a declared type is, for the effects of reading or writing it.
enum Io {
    /// These std types (paths whose rules say what using them does). None: it is in memory,
    /// or a type of this crate, whose `Read`/`Write` implementations are linked.
    Std(Vec<&'static str>),
    /// A boxed `dyn` value that comes in through a parameter of these functions.
    Given(Vec<String>),
    Unknown,
}

/// Std readers and writers, by name, and the path the rules know them by ("": in memory, or
/// a pipe to a child already started).
const IO_TYPES: &[(&str, &str)] = &[
    ("Stdout", "std::io::Stdout"),
    ("StdoutLock", "std::io::StdoutLock"),
    ("Stderr", "std::io::Stderr"),
    ("StderrLock", "std::io::StderrLock"),
    ("Stdin", "std::io::Stdin"),
    ("StdinLock", "std::io::StdinLock"),
    ("File", "std::fs::File"),
    ("TcpStream", "std::net::TcpStream"),
    ("UnixStream", "std::os::unix::net::UnixStream"),
    ("Vec", ""),
    ("VecDeque", ""),
    ("String", ""),
    ("Cursor", ""),
    ("Sink", ""),
    ("Empty", ""),
    ("ChildStdin", ""),
    ("ChildStdout", ""),
    ("ChildStderr", ""),
];

/// What a reader or writer of declared type `t` is. A wrapper (`BufWriter<File>`,
/// `AutoStream<Stderr>`) reads or writes what it wraps.
fn io_kind(k: &Crate, own_io: &BTreeSet<String>, t: &str) -> Io {
    if let Some(b) = boxed_dyn(t) {
        // The index spells out the `'static` a signature leaves implicit.
        let norm = |s: &str| s.split_whitespace().collect::<String>().replace("+'static", "");
        let b = norm(&b);
        let given: Vec<String> = k
            .fns
            .values()
            .filter(|g| g.owner.is_none() && !g.is_static)
            .filter(|g| {
                let d = &g.display;
                let r = d.split_once('(').map_or("", |(_, r)| r);
                let params = match r.split_once(") ->") {
                    Some((a, _)) => a,
                    None => r.rsplit_once(')').map_or(r, |(a, _)| a),
                };
                norm(params).contains(&b)
            })
            .map(|g| g.id.clone())
            .collect();
        return if given.is_empty() { Io::Unknown } else { Io::Given(given) };
    }
    let words = type_words(t);
    if words.contains("dyn") || words.contains("impl") || words.iter().any(|w| w.len() == 1 && w.starts_with(|c: char| c.is_ascii_uppercase())) {
        return Io::Unknown;
    }
    let mut known = own_io.iter().any(|o| words.contains(o.as_str()));
    let mut paths = vec![];
    for (w, p) in IO_TYPES {
        if words.contains(w) {
            known = true;
            if !p.is_empty() {
                paths.push(*p);
            }
        }
    }
    if known { Io::Std(paths) } else { Io::Unknown }
}

/// What std `Read`/`Write` method `m` does on a value that can be of these declared types
/// (None: not known): the std methods whose rules say it, each possible only when the value
/// can be of several types, and holes for the types fnreach cannot tell.
fn io_calls(k: &Crate, own_io: &BTreeSet<String>, m: &str, line: usize, write: bool, types: Option<Vec<String>>) -> (Vec<(String, bool)>, Vec<Hole>) {
    let fx: &[&str] = if write { &["fs.write", "net", "stdout", "stderr"] } else { &["fs.read", "net", "stdin"] };
    let fx: BTreeSet<String> = fx.iter().map(|e| e.to_string()).collect();
    let kind = if write { "writer" } else { "reader" };
    let kinds: Vec<(String, Io)> = match types {
        Some(mut ts) => {
            ts.sort();
            ts.dedup();
            ts.into_iter().map(|t| { let i = io_kind(k, own_io, &t); (t, i) }).collect()
        }
        None => vec![(String::new(), Io::Unknown)],
    };
    let maybe = kinds.len() > 1;
    let (mut paths, mut holes) = (vec![], vec![]);
    let mut unknown_at = false;
    for (t, i) in kinds {
        match i {
            Io::Std(ps) => paths.extend(ps.into_iter().map(|p| (format!("{p}::{m}"), maybe))),
            Io::Given(via) => holes.push(Hole {
                line,
                what: format!("`.{m}()` on a `{t}` handed in through `{}`", via.iter().map(|v| v.trim_start_matches("crate::")).collect::<Vec<_>>().join("`, `")),
                name: None,
                fx: fx.clone(),
                via,
            }),
            Io::Unknown if !unknown_at => {
                unknown_at = true;
                holes.push(Hole { line, what: format!("`.{m}()` on a {kind} whose type is not known (a file? a socket?)"), name: None, fx: fx.clone(), via: vec![] })
            }
            Io::Unknown => {}
        }
    }
    (paths, holes)
}

/// Whether `m` is a std `Write` method (true) or `Read`/`BufRead` one (false) that reads or
/// writes the stream.
fn io_method(m: &str) -> Option<bool> {
    match m {
        "write" | "write_all" | "write_fmt" | "write_vectored" | "flush" => Some(true),
        "read" | "read_exact" | "read_to_end" | "read_to_string" | "read_line" | "read_until" | "read_vectored" | "fill_buf" => Some(false),
        _ => None,
    }
}

/// The method call `.m()` at `line`, `col` reads or writes a parameter of `f` known only by
/// `Read` or `Write` (`w: &mut dyn Write`, `w: W` with `W: Write`): its position, and whether
/// it writes.
fn io_param(k: &Crate, guess: &Guess, f: &Func, m: &str, line: usize, col: usize) -> Option<(usize, bool)> {
    let write = io_method(m)?;
    if !f.recv_direct.contains(&(line, col)) {
        return None;
    }
    let (h, _, _) = f.recv_heads.get(&(line, col))?;
    let pos = f.params.iter().find(|(_, p)| p == h).map(|(i, _)| *i)?;
    let Some(Ty::Trait(t)) = f.recv_rtys.get(&(line, col)).and_then(|t| guess.ty(f, t, 0)) else { return None };
    let _ = k;
    let ok = if write { t == "std::io::Write" } else { t == "std::io::Read" || t == "std::io::BufRead" };
    ok.then_some((pos, write))
}

/// What the callees of the call at `line`, `col` in `id` do to the argument at `apos`: for
/// each, whether it writes (true) or reads it. The crate's callees by their `io_params`, a
/// dependency's by its summary's `io PATH`.
#[allow(clippy::too_many_arguments)]
fn callee_io(
    k: &Crate,
    io: &BTreeMap<String, BTreeSet<(usize, bool)>>,
    targets: Option<&Vec<String>>,
    ext_calls: Option<&BTreeSet<(String, usize)>>,
    line: usize,
    args: &CallArgs,
    apos: usize,
    ext: &Extern,
) -> (Vec<bool>, Vec<String>) {
    let (mut out, mut who) = (vec![], vec![]);
    for g in targets.into_iter().flatten() {
        let shift = (args.path_call && k.fns[g].is_method) as usize;
        for (gp, w) in io.get(g).into_iter().flatten() {
            if gp + shift == apos {
                out.push(*w);
                who.push(g.trim_start_matches("crate::").to_string());
            }
        }
    }
    for (p, _) in ext_calls.into_iter().flatten().filter(|(_, l)| *l == line) {
        for (kind, pos, is_method) in ext.get(&format!("io {p}")).into_iter().flatten() {
            let shift = (args.path_call && *is_method) as usize;
            if pos.parse::<usize>().is_ok_and(|gp| gp + shift == apos) {
                out.push(kind == "write");
                who.push(p.clone());
            }
        }
    }
    (out, who)
}

/// The parameters each function reads or writes through std `Read`/`Write`: its own calls on
/// them (and `write!`s), then those it hands to a function that does, a few calls deep.
fn io_params(k: &Crate, guess: &Guess, ids: &[String], links: &[Link], ext_calls: &BTreeMap<String, BTreeSet<(String, usize)>>, ext: &Extern) -> BTreeMap<String, BTreeSet<(usize, bool)>> {
    let pos_of = |f: &Func, n: &str| f.params.iter().find(|(_, p)| p == n).map(|(i, _)| *i);
    let mut io: BTreeMap<String, BTreeSet<(usize, bool)>> = BTreeMap::new();
    for f in k.fns.values() {
        let mut s = BTreeSet::new();
        for (m, l, c, _) in &f.method_calls {
            s.extend(io_param(k, guess, f, m, *l, *c));
        }
        for (_, p, t) in &f.macro_writes {
            let (Some(p), Some(t)) = (p, t) else { continue };
            if let (Some(pos), Some(Ty::Trait(tr))) = (pos_of(f, p), guess.ty(f, t, 0)) {
                if tr == "std::io::Write" {
                    s.insert((pos, true));
                }
            }
        }
        if !s.is_empty() {
            io.insert(f.id.clone(), s);
        }
    }
    // A reader or writer kept in a struct: the fields the struct's methods read or write,
    // by the struct's name. A field holds a reader or writer if its type is one of the
    // struct's type parameters (`writer: W`) or std `Read`/`Write` behind `dyn`.
    let param_fields: BTreeSet<(&str, &str)> =
        k.modules.values().flat_map(|m| &m.param_fields).map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let io_field = |f: &Func, t: &RTy| -> Option<(String, String)> {
        let RTy::Field(b, name) = t else { return None };
        if **b != RTy::SelfTy {
            return None;
        }
        let st = self_struct(f.self_ty.as_deref()?);
        let ok = param_fields.contains(&(st, name.as_str()))
            || matches!(guess.ty(f, t, 0), Some(Ty::Trait(tr)) if tr.starts_with("std::io::"));
        ok.then(|| (st.to_string(), name.clone()))
    };
    let mut fields: BTreeSet<(String, String, bool)> = BTreeSet::new();
    for f in k.fns.values().filter(|f| f.self_ty.is_some()) {
        for (m, l, c, _) in &f.method_calls {
            if let (Some(w), Some((st, n))) = (io_method(m), f.recv_rtys.get(&(*l, *c)).and_then(|t| io_field(f, t))) {
                fields.insert((st, n, w));
            }
        }
        for (_, _, t) in &f.macro_writes {
            if let Some((st, n)) = t.as_ref().and_then(|t| io_field(f, t)) {
                fields.insert((st, n, true));
            }
        }
    }
    for _ in 0..8 {
        let mut add: Vec<(String, (usize, bool))> = vec![];
        let mut add_f: Vec<(String, String, bool)> = vec![];
        for (id, l) in ids.iter().zip(links) {
            let f = &k.fns[id];
            for ((line, col), args) in &f.const_args {
                for (apos, p) in args.fwd.iter().chain(&args.given) {
                    let Some(fpos) = pos_of(f, p) else { continue };
                    let (ws, _) = callee_io(k, &io, l.4.get(&(*line, *col)), ext_calls.get(id), *line, args, *apos, ext);
                    for w in ws {
                        if !io.get(id).is_some_and(|s| s.contains(&(fpos, w))) {
                            add.push((id.clone(), (fpos, w)));
                        }
                    }
                }
                // `self.formatter.write_null(&mut self.writer)`: the field, handed on.
                for (apos, t) in &args.tys {
                    let Some((st, n)) = io_field(f, t) else { continue };
                    let (ws, _) = callee_io(k, &io, l.4.get(&(*line, *col)), ext_calls.get(id), *line, args, *apos, ext);
                    for w in ws {
                        if !fields.contains(&(st.clone(), n.clone(), w)) {
                            add_f.push((st.clone(), n.clone(), w));
                        }
                    }
                }
            }
            // `Self { writer }`: a parameter kept in a field the struct reads or writes.
            for (st, n, p) in &f.param_stores {
                let st = if st == "Self" { f.self_ty.as_deref().map(self_struct).unwrap_or("") } else { st.as_str() };
                let Some(fpos) = pos_of(f, p) else { continue };
                for w in [true, false] {
                    if fields.contains(&(st.to_string(), n.clone(), w)) && !io.get(id).is_some_and(|s| s.contains(&(fpos, w))) {
                        add.push((id.clone(), (fpos, w)));
                    }
                }
            }
        }
        if add.is_empty() && add_f.is_empty() {
            break;
        }
        for (id, x) in add {
            io.entry(id).or_default().insert(x);
        }
        fields.extend(add_f);
    }
    io
}

/// An import of std's own (`std::io`, `core::fmt`, `alloc::vec`).
fn std_module(u: &[String]) -> bool {
    matches!(u.first().map(String::as_str), Some("std" | "core" | "alloc"))
}

/// The struct an impl is for, by its name: `Serializer` for `&'a mut Serializer<W, F>`.
fn self_struct(t: &str) -> &str {
    let t = t.split('<').next().unwrap_or(t);
    let t = t.rsplit(|c: char| c.is_whitespace() || c == '&').find(|x| !x.is_empty()).unwrap_or(t);
    last_seg(t)
}

/// A reader or writer of a known std type handed to a function that reads or writes that
/// parameter (`to_writer(&mut file, ..)`, `render(&mut io::stderr())`), or written to with
/// `write!`: the effect of reading or writing it, in the caller. Possible only when the call
/// can run several functions and not all of them use it.
#[allow(clippy::too_many_arguments)]
fn io_handed(
    k: &Crate,
    guess: &Guess,
    ids: &[String],
    links: &mut [Link],
    io: &BTreeMap<String, BTreeSet<(usize, bool)>>,
    ext_calls: &BTreeMap<String, BTreeSet<(String, usize)>>,
    ext: &Extern,
    rules: &[(String, String)],
    own_io: &BTreeSet<String>,
) {
    for (id, l) in ids.iter().zip(links.iter_mut()) {
        let f = &k.fns[id];
        // (line, the writer's type, writes?, through what, possible only)
        let mut found: Vec<(usize, Ty, bool, String, bool)> = vec![];
        for ((line, col), args) in &f.const_args {
            let targets = l.4.get(&(*line, *col));
            for (apos, rt) in &args.tys {
                let (ws, who) = callee_io(k, io, targets, ext_calls.get(id), *line, args, *apos, ext);
                if ws.is_empty() {
                    continue;
                }
                let Some(t) = guess.ty(f, rt, 0) else { continue };
                let maybe = targets.is_some_and(|ts| ts.len() > ws.len());
                let mut ws = ws;
                ws.sort();
                ws.dedup();
                for w in ws {
                    found.push((*line, t.clone(), w, format!("handed to `{}`", who[0]), maybe));
                }
            }
        }
        for (line, p, t) in &f.macro_writes {
            if p.is_some() {
                continue;
            }
            if let Some(t) = t.as_ref().and_then(|t| guess.ty(f, t, 0)) {
                found.push((*line, t, true, "`write!`".into(), false));
            }
        }
        for (line, t, w, how, maybe) in found {
            if matches!(t, Ty::Trait(_) | Ty::Iter(_) | Ty::ExtAny(_)) {
                continue;
            }
            let text = ty_text(&t);
            let Io::Std(paths) = io_kind(k, own_io, &text) else { continue };
            for p in paths {
                let path = format!("{p}::{}", if w { "write_all" } else { "read" });
                let Some(e) = match_rule(rules, &path) else { continue };
                if !l.1.contains_key(&e) {
                    l.1.insert(e.clone(), Reason::Direct { source: format!("{path} (a `{text}` {how})"), line });
                    if maybe {
                        l.2.insert(e.clone());
                    }
                } else if !maybe {
                    l.2.remove(&e);
                }
                l.3.push((vec![], Src::Fx(vec![e])));
            }
        }
    }
}

/// The `Box<dyn ..>` (or `Arc`, `Rc`) in a type's text.
fn boxed_dyn(t: &str) -> Option<String> {
    for b in ["Box<dyn ", "Arc<dyn ", "Rc<dyn "] {
        let Some(i) = t.find(b) else { continue };
        let s = &t[i..];
        let mut depth = 0;
        for (j, ch) in s.char_indices() {
            match ch {
                '<' => depth += 1,
                '>' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(s[..=j].to_string());
                    }
                }
                _ => {}
            }
        }
    }
    None
}

/// The declared types a reader or writer at a method call can have: the variable or field
/// it is, or the variables and fields the method that gives it returns (`self.stderr()`:
/// `stdout` in one branch, `w` in another). None when that is not known.
fn io_types(k: &Crate, x: &Exact, f: &Func, file: usize, at: (usize, usize)) -> Option<Vec<String>> {
    if f.recv_direct.contains(&at) {
        let (h, l, c) = f.recv_heads.get(&at)?;
        return Some(vec![decl_ty(x.ix.decl(file, *l, *c, h)?)]);
    }
    let (m, l, c) = f.recv_call.get(&at)?;
    returned_types(k, x, x.ix.at(file, *l, *c, m)?, 0)
}

fn decl_ty(d: &str) -> String {
    d.split_once(": ").map_or(d, |(_, t)| t).to_string()
}

/// The declared types of what the functions a symbol names return, through the methods they
/// return the result of.
fn returned_types(k: &Crate, x: &Exact, sym: scip::Sym, depth: usize) -> Option<Vec<String>> {
    let gs = x.targets(k, sym);
    if gs.is_empty() || depth > 4 {
        return None;
    }
    let mut out = vec![];
    for g in &gs {
        let g = &k.fns[g];
        let gfile = *x.covered.get(&g.id)?;
        if g.rets.is_empty() {
            return None;
        }
        for (n, l, c) in &g.rets {
            match n.strip_prefix('.') {
                _ if n == "?" => return None,
                Some(m) => out.extend(returned_types(k, x, x.ix.at(gfile, *l, *c, m)?, depth + 1)?),
                None => out.push(decl_ty(x.ix.decl(gfile, *l, *c, n)?)),
            }
        }
    }
    Some(out)
}

/// The declared type of a method call's receiver, when the receiver is a variable or field
/// itself and its type is concrete: not a type parameter, `Self` of a trait, `dyn` or `impl`.
fn concrete_recv<'a>(k: &Crate, ix: &'a scip::Index, f: &Func, file: usize, at: (usize, usize)) -> Option<&'a str> {
    if !f.recv_direct.contains(&at) {
        return None;
    }
    let (h, l, c) = f.recv_heads.get(&at)?;
    let d = ix.decl(file, *l, *c, h)?;
    let ty = d.split_once(": ").map_or(d, |(_, t)| t);
    let words = type_words(ty);
    if words.contains("dyn") || words.contains("impl") || (words.contains("Self") && f.self_ty.is_none()) {
        return None;
    }
    // A type parameter: one capital letter, or a name the signature declares as one (of the
    // function, or of the functions it is a closure in).
    let mut sigs = vec![f.display.as_str()];
    let mut o = f.owner.as_deref();
    while let Some(g) = o.and_then(|o| k.fns.get(o)) {
        sigs.push(g.display.as_str());
        o = g.owner.as_deref();
    }
    let param = |w: &str| {
        (w.len() == 1 && w.starts_with(|c: char| c.is_ascii_uppercase()))
            || sigs.iter().any(|s| s.contains(&format!("<{w}")) || s.contains(&format!(", {w}")) || s.contains(&format!("{w}:")))
    };
    if words.iter().any(|w| w.starts_with(|c: char| c.is_ascii_uppercase()) && param(w)) {
        return None;
    }
    Some(ty)
}

/// A call into a crate there is no summary of (and no rule for): a hole, unless it is std or a
/// binding crate (`*-sys`, `libc`, `windows*`: their effects are what the rules name).
fn unsummarized(x: &Exact, sym: scip::Sym, ext: &Extern, line: usize) -> Option<Hole> {
    let ix = x.ix;
    let s = ix.symbol(sym);
    if !s.ends_with(").") || !ix.defs(sym).is_empty() {
        return None;
    }
    let p = ix.path(sym)?;
    let root = p.split("::").next()?;
    // This crate's own code that the index has no definition of is generated: derives
    // (`Clone::clone`) and macros, which the effect rules leave out.
    if root == "std" || x.own.contains(root) || ext.contains_key(&format!("crate {root}")) || crate::deps::skipped(root) {
        return None;
    }
    if let Some(h) = missing(&p, ext, line) {
        return Some(h);
    }
    Some(Hole { line, what: format!("`{p}`, in `{root}`, which fnreach has no summary of"), name: None, fx: BTreeSet::new(), via: vec![] })
}

/// A call into a dependency whose source is not on this machine: a hole.
fn missing(p: &str, ext: &Extern, line: usize) -> Option<Hole> {
    let root = p.split("::").next()?;
    ext.contains_key(&format!("missing {root}")).then(|| Hole {
        line,
        what: format!("`{p}`, in `{root}`, a dependency whose source is not on this machine (not downloaded: for another platform?)"),
        name: None,
        fx: BTreeSet::new(),
        via: vec![],
    })
}

/// Can `callee` have `effect` when called with these arguments? Not if every source of the
/// effect in it runs only under parameter values the arguments rule out: `fn open(.., create:
/// bool)` creates directories only `if create`, and `open(.., false)` does not; the arm
/// `Action::Login(..)` of a `match action` is not run by `perform(Action::Get(..))`. A
/// parameter the callee passes on as it is takes its value with it, a few calls deep.
fn allowed(
    k: &Crate,
    sites: &BTreeMap<String, Vec<Site>>,
    srcs: &BTreeMap<String, Vec<(Guard, Src)>>,
    callee: &str,
    args: &Option<CallArgs>,
    effect: &str,
) -> bool {
    let Some(args) = args else { return true };
    if args.lits.is_empty() {
        return true;
    }
    let fixed = fixed_params(&k.fns[callee], args, &[]);
    if fixed.is_empty() {
        return true;
    }
    guarded_has(k, sites, srcs, callee, &fixed, effect, FWD_DEPTH)
}

/// How many calls a fixed parameter is followed through when it is passed on.
const FWD_DEPTH: usize = 3;

/// The parameters of `g` whose value a call's arguments give: the literal ones, and the
/// caller's own parameters of known value (`known`) passed on as they are.
pub fn fixed_params(g: &Func, args: &CallArgs, known: &[(String, ArgLit)]) -> Vec<(String, ArgLit)> {
    // In a path call `T::f(x, ..)` to a method, the receiver is the first argument.
    let shift = (args.path_call && g.is_method) as usize;
    let name = |pos: usize| pos.checked_sub(shift).and_then(|p| g.params.iter().find(|(q, _)| *q == p)).map(|(_, n)| n.clone());
    let mut out = vec![];
    for (pos, lit) in &args.lits {
        if let Some(n) = name(*pos) {
            out.push((n, lit.clone()));
        }
    }
    for (pos, p) in &args.fwd {
        if let (Some(n), Some((_, lit))) = (name(*pos), known.iter().find(|(m, _)| m == p)) {
            out.push((n, lit.clone()));
        }
    }
    out
}

/// Does `f` have `effect` with its parameters fixed as in `fixed`? A closure written in `f` is
/// part of its body: its `if create { .. }` tests `f`'s parameter.
fn guarded_has(
    k: &Crate,
    sites: &BTreeMap<String, Vec<Site>>,
    srcs: &BTreeMap<String, Vec<(Guard, Src)>>,
    f: &str,
    fixed: &[(String, ArgLit)],
    effect: &str,
    depth: usize,
) -> bool {
    let ruled_out = |guard: &Guard| guard.iter().any(|(n, want)| fixed.iter().any(|(m, lit)| m == n && !want.admits(lit)));
    let own = |t: &String| k.fns[f].closures.iter().any(|(c, _, _)| c == t);
    srcs[f].iter().filter(|(guard, _)| !ruled_out(guard)).any(|(_, src)| match src {
        Src::Fx(fx) => fx.iter().any(|e| e == effect),
        Src::Site(i) => {
            let (targets, _, _, args) = &sites[f][*i];
            targets.iter().any(|t| {
                if own(t) {
                    guarded_has(k, sites, srcs, t, fixed, effect, depth)
                } else if !k.fns[t].effects.contains_key(effect) {
                    false
                } else {
                    // What `f` passes on to `t` of the values it was given.
                    let next = match args {
                        Some(a) if depth > 0 => fixed_params(&k.fns[t], a, fixed),
                        _ => vec![],
                    };
                    next.is_empty() || guarded_has(k, sites, srcs, t, &next, effect, depth - 1)
                }
            })
        }
    })
}

fn rollup(k: &mut Crate, path: &str) {
    let children = k.modules[path].children.clone();
    for c in &children {
        rollup(k, c);
    }
    // An effect is possible only in the module if it is possible only in every child that has it;
    // certain children go first, so the witness follows one of them.
    let mut eff = EffectMap::new();
    let mut sure = BTreeSet::new();
    let mut errors = BTreeSet::new();
    let mut todo = 0;
    let mut from: Vec<(String, &EffectMap, &BTreeSet<String>)> = vec![];
    for fid in &k.modules[path].fns {
        let f = &k.fns[fid];
        from.push((fid.clone(), &f.effects, &f.unsure));
        if f.is_pub && f.trait_impl.is_none() {
            errors.extend(f.errors.iter().cloned());
        }
        todo += f.todo as usize;
    }
    for c in &children {
        let cm = &k.modules[c];
        from.push((c.clone(), &cm.effects, &cm.unsure));
        if cm.is_pub {
            errors.extend(cm.errors.iter().cloned());
        }
        todo += cm.todo;
    }
    for certain in [true, false] {
        for (node, effects, unsure) in &from {
            for e in effects.keys().filter(|e| unsure.contains(*e) != certain) {
                if certain {
                    sure.insert(e.clone());
                }
                eff.entry(e.clone()).or_insert(Reason::Child { node: node.clone() });
            }
        }
    }
    let unsure = eff.keys().filter(|e| !sure.contains(*e)).cloned().collect();
    let mut unknown = EffectMap::new();
    for fid in &k.modules[path].fns {
        for e in k.fns[fid].unknown.keys().filter(|e| !eff.contains_key(*e) && !e.contains('@')) {
            unknown.entry(e.clone()).or_insert(Reason::Child { node: fid.clone() });
        }
    }
    for c in &children {
        for e in k.modules[c].unknown.keys().filter(|e| !eff.contains_key(*e)) {
            unknown.entry(e.clone()).or_insert(Reason::Child { node: c.clone() });
        }
    }
    let m = k.modules.get_mut(path).unwrap();
    m.effects = eff;
    m.unsure = unsure;
    m.unknown = unknown;
    m.errors = errors;
    m.todo = todo;
}

/// A receiver's type, worked out from what syntax says about it (`RTy`) and the crate's names.
#[derive(Debug, Clone)]
enum Ty {
    /// A path type: `crate::core::Workspace`, `std::path::PathBuf`, `Option` (prelude), with
    /// its type arguments (None: unknown).
    P { path: String, args: Vec<Option<Ty>> },
    /// A trait object or a bounded type parameter: the trait's path.
    Trait(String),
    /// An iterator over this type (`impl Iterator<Item = T>`, `v.iter()`).
    Iter(Box<Ty>),
    /// Some type from outside the crate, not known which (what a method of one returns), and
    /// the crate it came from (`gix`), when known.
    ExtAny(Option<String>),
}

/// A type as it would be written, with the last segment of each path (`AutoStream<Stderr>`):
/// for `io_kind`.
fn ty_text(t: &Ty) -> String {
    match t {
        Ty::P { path, args } if args.is_empty() => last_seg(path).to_string(),
        Ty::P { path, args } => {
            let args: Vec<String> = args.iter().map(|a| a.as_ref().map_or("_".to_string(), ty_text)).collect();
            format!("{}<{}>", last_seg(path), args.join(", "))
        }
        Ty::Trait(p) => format!("dyn {}", last_seg(p)),
        Ty::Iter(_) | Ty::ExtAny(_) => "impl _".into(),
    }
}

impl Ty {
    fn arg(&self, i: usize) -> Option<Ty> {
        match self {
            Ty::P { args, .. } => args.get(i).cloned().flatten(),
            _ => None,
        }
    }

    fn wrap(name: &str, t: Option<Ty>) -> Option<Ty> {
        Some(Ty::P { path: name.to_string(), args: vec![Some(t?)] })
    }

    /// A map's element: the tuple `(key, value)`.
    fn pair(map: &Ty) -> Ty {
        Ty::P { path: TUPLE.to_string(), args: vec![map.arg(0), map.arg(1)] }
    }
}

/// What a method call can run, by its receiver's type.
#[derive(Debug)]
enum Recv {
    /// These crate functions: a crate type's method, or a trait's implementations.
    Fns(Vec<String>),
    /// A method of a type from outside the crate: no crate method is linked by name. Its
    /// effects: by the type's path when it is known (a dependency summary, or a rule), else
    /// possibly those of the methods of that name in the crate the value came from.
    Outside(Option<String>, Option<String>),
    Unknown,
}

/// Std builders: their setters return the builder (`OpenOptions::new().read(true).write(true)`).
const STD_BUILDERS: &[(&str, &[&str])] = &[
    (
        "std::fs::OpenOptions",
        &[
            "read", "write", "append", "truncate", "create", "create_new", "mode", "custom_flags", "share_mode",
            "access_mode", "attributes", "security_qos_flags",
        ],
    ),
    (
        "std::process::Command",
        &[
            "arg", "args", "raw_arg", "arg0", "env", "envs", "env_remove", "env_clear", "current_dir", "stdin",
            "stdout", "stderr", "uid", "gid", "groups", "process_group", "creation_flags", "pre_exec",
        ],
    ),
    ("std::fs::DirBuilder", &["recursive", "mode"]),
    ("std::thread::Builder", &["name", "stack_size"]),
];
/// Std functions that return a type other than their own: `File::options()`.
/// (Through its `Result` or `Option`, if it returns one.)
const STD_RETURNS: &[(&str, &str)] = &[
    // Methods: what they return, through the `io::Result` or `Option` around it.
    ("std::fs::OpenOptions::open", "std::fs::File"),
    ("std::fs::File::try_clone", "std::fs::File"),
    ("std::fs::File::metadata", "std::fs::Metadata"),
    ("std::fs::DirEntry::path", "std::path::PathBuf"),
    ("std::fs::DirEntry::metadata", "std::fs::Metadata"),
    ("std::path::Path::join", "std::path::PathBuf"),
    ("std::path::Path::to_path_buf", "std::path::PathBuf"),
    ("std::path::Path::with_extension", "std::path::PathBuf"),
    ("std::path::Path::with_file_name", "std::path::PathBuf"),
    ("std::path::Path::canonicalize", "std::path::PathBuf"),
    ("std::path::Path::read_link", "std::path::PathBuf"),
    ("std::path::Path::parent", "std::path::Path"),
    ("std::path::Path::metadata", "std::fs::Metadata"),
    ("std::path::Path::symlink_metadata", "std::fs::Metadata"),
    ("std::path::Path::read_dir", "std::fs::ReadDir"),
    ("std::path::PathBuf::join", "std::path::PathBuf"),
    ("std::path::PathBuf::as_path", "std::path::Path"),
    ("std::path::PathBuf::to_path_buf", "std::path::PathBuf"),
    ("std::path::PathBuf::with_extension", "std::path::PathBuf"),
    ("std::path::PathBuf::with_file_name", "std::path::PathBuf"),
    ("std::path::PathBuf::canonicalize", "std::path::PathBuf"),
    ("std::path::PathBuf::parent", "std::path::Path"),
    ("std::path::PathBuf::metadata", "std::fs::Metadata"),
    ("std::path::PathBuf::symlink_metadata", "std::fs::Metadata"),
    ("std::path::PathBuf::read_dir", "std::fs::ReadDir"),
    ("std::process::Command::spawn", "std::process::Child"),
    ("std::net::TcpListener::accept", "std::net::TcpStream"),
    ("std::fs::File::options", "std::fs::OpenOptions"),
    ("std::fs::read_dir", "std::fs::ReadDir"),
    ("std::fs::metadata", "std::fs::Metadata"),
    ("std::fs::symlink_metadata", "std::fs::Metadata"),
    ("std::fs::canonicalize", "std::path::PathBuf"),
    ("std::fs::read_link", "std::path::PathBuf"),
    ("std::fs::read_to_string", "std::string::String"),
    ("std::env::current_dir", "std::path::PathBuf"),
    ("std::env::current_exe", "std::path::PathBuf"),
    ("std::env::temp_dir", "std::path::PathBuf"),
    ("std::env::var", "std::string::String"),
    ("std::env::var_os", "std::ffi::OsString"),
    ("std::env::args", "std::env::Args"),
    ("std::env::args_os", "std::env::ArgsOs"),
    ("std::env::vars", "std::env::Vars"),
    ("std::env::vars_os", "std::env::VarsOs"),
    ("std::io::stdin", "std::io::Stdin"),
    ("std::io::stdout", "std::io::Stdout"),
    ("std::io::stderr", "std::io::Stderr"),
    ("std::thread::spawn", "std::thread::JoinHandle"),
    ("std::thread::current", "std::thread::Thread"),
];
/// The path a tuple type has here (its parts are its arguments).
const TUPLE: &str = "(..)";
/// Types named without a path (the prelude): outside the crate.
const PRELUDE_TYPES: &[&str] = &["Option", "Result", "Vec", "String", "Box"];
/// Types that dereference to their first type argument.
const DEREF_TYPES: &[&str] = &[
    "Ref", "RefMut", "MutexGuard", "RwLockReadGuard", "RwLockWriteGuard", "Box", "Rc", "Arc", "ManuallyDrop", "Pin",
    "LazyLock", "LazyCell", "Lazy", "Cow", "AssertUnwindSafe",
];
/// Collections that iterate over their first type argument.
const SEQ_TYPES: &[&str] = &["Vec", "VecDeque", "HashSet", "BTreeSet", "IndexSet", "BinaryHeap"];
/// Maps: keys are the first type argument, values the second.
const MAP_TYPES: &[&str] = &["HashMap", "BTreeMap", "IndexMap"];
const ITER_TRAITS: &[&str] = &["Iterator", "IntoIterator", "DoubleEndedIterator", "ExactSizeIterator"];
/// Iterator methods that give an iterator over the same elements.
const ITER_KEEP: &[&str] = &[
    "iter", "into_iter", "iter_mut", "filter", "rev", "skip", "take", "chain", "peekable", "cloned", "copied", "inspect",
    "by_ref", "step_by", "fuse", "skip_while", "take_while", "sorted", "dedup", "unique",
];
/// Methods that, of the types a program commonly has, only `Path` (and `PathBuf`) has: each
/// asks the file system.
const PATH_ONLY_METHODS: &[&str] = &["is_file", "is_dir", "is_symlink", "try_exists", "canonicalize", "symlink_metadata", "read_link"];
/// `Iterator`'s adapters that walk only the iterator they are called on.
const STD_ITER_ADAPTERS: &[&str] = &[
    "rev", "enumerate", "skip", "take", "step_by", "peekable", "cloned", "copied", "filter", "map", "filter_map",
    "inspect", "take_while", "skip_while", "map_while", "fuse", "by_ref", "scan",
];
/// Methods of std's collections, strings and paths that start an iterator over them.
const STD_ITER_SOURCES: &[&str] = &[
    "iter", "iter_mut", "chars", "bytes", "char_indices", "lines", "keys", "values", "values_mut", "into_keys",
    "into_values", "drain", "windows", "chunks", "chunks_exact", "split_whitespace", "split_terminator", "splitn",
    "rsplit", "match_indices", "components", "ancestors",
];
/// Iterator methods that give one element (as an `Option`).
const ITER_ONE: &[&str] = &["next", "last", "nth", "min", "max", "find", "peek", "next_back", "min_by_key", "max_by_key", "min_by", "max_by"];
/// Methods whose result is whatever a closure or a type parameter says, on any type.
const GENERIC_RESULT_METHODS: &[&str] = &[
    "into", "try_into", "parse", "collect", "fold", "map", "and_then", "then", "unwrap_or_else", "unwrap_or",
    "unwrap_or_default", "get_or_init", "get_or_try_init", "get_or_insert_with", "in_scope", "with", "scope", "join",
    "downcast", "downcast_ref", "downcast_mut", "deserialize", "get", "get_mut", "remove", "insert", "pop", "next",
    "last", "first", "iter", "into_inner", "extract", "call", "run", "invoke", "build",
];

/// Methods of std's traits that do nothing but compute (`ToString`, `Clone`, `Into`, `Eq`,
/// `Ord`, `Hash`, `AsRef`, `Borrow`, `Default`): on a type from outside the crate they are not
/// looked up by the type's path, which a rule such as `std::net` would match.
const PURE_TRAIT_METHODS: &[&str] = &[
    "to_string", "clone", "to_owned", "into", "try_into", "from", "try_from", "fmt", "eq", "ne", "cmp",
    "partial_cmp", "lt", "le", "gt", "ge", "hash", "as_ref", "as_mut", "borrow", "borrow_mut", "default",
];

/// Telling method receivers apart without an index.
struct Guess<'a> {
    k: &'a Crate,
    r: &'a Resolver<'a>,
    by_type: &'a BTreeMap<(String, String), Vec<String>>,
    by_name: &'a BTreeMap<String, Vec<String>>,
    /// (struct, field) -> the module declaring it and its type; None when two structs of that
    /// name disagree.
    fields: HashMap<(String, String), Option<(String, DTy)>>,
    /// Crate type -> the module of its `Deref` impl and its `Target`.
    derefs: HashMap<String, Option<(String, DTy)>>,
    /// First segments of paths outside the crate: `std` and the dependencies with summaries.
    roots: BTreeSet<String>,
    /// Names of the crate's own types.
    types: BTreeSet<String>,
    /// Names of the crate's own traits.
    traits: BTreeSet<String>,
    /// (trait, type) of the crate's trait impls, by their last names.
    trait_impls: HashSet<(String, String)>,
    /// (dependency, method name) -> the summarized paths of its methods of that name.
    ext_methods: HashMap<(String, String), Vec<String>>,
    /// Dependency methods that return their own type (see `deps::into_iter_next`).
    self_ret: HashSet<String>,
    /// Type aliases, the crate's and its dependencies': path -> type parameters, the module
    /// the target is written in ("" for a dependency's, whose paths are absolute), target.
    aliases: HashMap<String, (Vec<String>, String, DTy)>,
    on: bool,
}

impl<'a> Guess<'a> {
    fn new(
        k: &'a Crate,
        r: &'a Resolver<'a>,
        by_type: &'a BTreeMap<(String, String), Vec<String>>,
        by_name: &'a BTreeMap<String, Vec<String>>,
        ext: &Extern,
    ) -> Self {
        let mut fields: HashMap<(String, String), Option<(String, DTy)>> = HashMap::new();
        for m in k.modules.values() {
            for (key, d) in &m.fields {
                let v = Some((m.path.clone(), d.clone()));
                fields
                    .entry(key.clone())
                    .and_modify(|old| {
                        if old.as_ref().map(|o| &o.1) != Some(d) {
                            *old = None
                        }
                    })
                    .or_insert(v);
            }
        }
        let mut derefs: HashMap<String, Option<(String, DTy)>> = HashMap::new();
        for m in k.modules.values() {
            for (t, d) in &m.derefs {
                let v = Some((m.path.clone(), d.clone()));
                derefs.entry(t.clone()).and_modify(|old| *old = None).or_insert(v);
            }
        }
        let mut roots: BTreeSet<String> =
            ext.keys().filter(|p| !p.contains(' ')).filter_map(|p| p.split("::").next()).map(String::from).collect();
        roots.extend(ext.keys().filter_map(|p| p.strip_prefix("crate ")).map(String::from));
        roots.insert("std".into());
        let mut aliases: HashMap<String, (Vec<String>, String, DTy)> = HashMap::new();
        for (p, v) in ext {
            let (Some(path), Some((params, target, _))) = (p.strip_prefix("type "), v.first()) else { continue };
            if let Some(d) = crate::parse::dty_str(target) {
                let params = params.split(',').filter(|s| !s.is_empty()).map(String::from).collect();
                aliases.insert(path.to_string(), (params, String::new(), d));
            }
        }
        for m in k.modules.values() {
            for (name, (params, d)) in &m.aliases {
                aliases.insert(format!("{}::{name}", m.path), (params.clone(), m.path.clone(), d.clone()));
            }
        }
        let types = k.modules.values().flat_map(|m| m.types.iter().map(|t| t.name.clone())).collect();
        let traits = k.modules.values().flat_map(|m| m.types.iter().filter(|t| t.kind == "trait").map(|t| t.name.clone())).collect();
        let trait_impls: HashSet<(String, String)> = k
            .fns
            .values()
            .filter(|f| f.self_param.is_none())
            .filter_map(|f| Some((short_ty(f.trait_impl.as_deref()?).to_string(), impl_base(f.self_ty.as_deref()?).to_string())))
            .collect();
        let mut ext_methods: HashMap<(String, String), Vec<String>> = HashMap::new();
        for p in ext.keys().filter(|p| !p.contains(' ')) {
            let segs: Vec<&str> = p.split("::").collect();
            // `crate::Type::method`: a type's name starts with a capital.
            if segs.len() >= 3 && segs[segs.len() - 2].starts_with(|c: char| c.is_ascii_uppercase()) {
                ext_methods.entry((segs[0].to_string(), segs[segs.len() - 1].to_string())).or_default().push(p.clone());
            }
        }
        for v in ext_methods.values_mut() {
            v.sort();
        }
        let self_ret = ext.keys().filter_map(|p| p.strip_prefix("self ")).map(String::from).collect();
        Guess {
            k,
            r,
            by_type,
            by_name,
            fields,
            derefs,
            roots,
            types,
            traits,
            trait_impls,
            ext_methods,
            self_ret,
            aliases,
            on: std::env::var_os("FNREACH_NO_RECV_TYPES").is_none(),
        }
    }

    fn is_std(&self, path: &str) -> bool {
        PRELUDE_TYPES.contains(&path) || path.starts_with("std::")
    }

    fn outside(&self, path: &str) -> bool {
        let first = path.split("::").next().unwrap_or("");
        PRELUDE_TYPES.contains(&first) || (path.contains("::") && self.roots.contains(first))
    }

    fn decl(&self, d: &DTy, module: &str, self_ty: Option<&str>) -> Option<Ty> {
        self.decl_in(d, module, self_ty, &[], 0)
    }

    /// `decl`, with the type parameters of an alias being expanded standing for `sub`.
    fn decl_in(&self, d: &DTy, module: &str, self_ty: Option<&str>, sub: &[(String, Option<Ty>)], depth: usize) -> Option<Ty> {
        if depth > 8 {
            return None;
        }
        match d {
            DTy::Path { segs, args } => {
                if let [one] = &segs[..] {
                    if let Some((_, t)) = sub.iter().find(|(p, _)| p == one) {
                        return t.clone();
                    }
                }
                // A dependency's alias: its paths are absolute already.
                let path = if module.is_empty() { segs.join("::") } else { self.r.resolve(module, self_ty, segs) };
                let args: Vec<Option<Ty>> =
                    args.iter().map(|a| a.as_ref().and_then(|a| self.decl_in(a, module, self_ty, sub, depth + 1))).collect();
                // `type Lints = BTreeMap<String, Lint>`: what it stands for.
                if let Some((params, m, target)) = self.aliases.get(&path) {
                    let st = if m.is_empty() { None } else { self_ty };
                    // A missing argument is the parameter's default, read in the alias's module.
                    let sub: Vec<(String, Option<Ty>)> = params
                        .iter()
                        .zip(args.into_iter().map(Some).chain(std::iter::repeat(None)))
                        .map(|(p, a)| {
                            let (name, def) = p.split_once('=').map(|(n, d)| (n, Some(d))).unwrap_or((p.as_str(), None));
                            let t = match (a, def) {
                                (Some(a), _) => a,
                                (None, Some(d)) if !m.is_empty() => {
                                    crate::parse::dty_str(d).and_then(|d| self.decl_in(&d, m, st, &[], depth + 1))
                                }
                                _ => None,
                            };
                            (name.to_string(), t)
                        })
                        .collect();
                    return self.decl_in(target, m, st, &sub, depth + 1);
                }
                // Guards and pointers: methods are called on what they point to.
                if self.outside(&path) && DEREF_TYPES.contains(&last_seg(&path)) {
                    return args.into_iter().next().flatten();
                }
                Some(Ty::P { path, args })
            }
            DTy::Dyn { segs, item } => {
                let path = if module.is_empty() { segs.join("::") } else { self.r.resolve(module, self_ty, segs) };
                if ITER_TRAITS.contains(&last_seg(&path)) {
                    let item = item.as_ref().and_then(|i| self.decl_in(i, module, self_ty, sub, depth + 1))?;
                    return Some(Ty::Iter(Box::new(item)));
                }
                Some(Ty::Trait(path))
            }
        }
    }

    /// What a crate type dereferences to.
    fn deref_of(&self, short: &str) -> Option<Ty> {
        let (m, d) = self.derefs.get(short)?.as_ref()?;
        self.decl(d, m, Some(short))
    }

    /// What a crate function returns, if there is exactly one.
    fn ret_of(&self, ts: &[String]) -> Option<Ty> {
        let [t] = ts else { return None };
        let g = self.k.fns.get(t)?;
        self.decl(g.ret.as_ref()?, &g.module, g.self_ty.as_deref())
    }

    fn ty(&self, f: &Func, t: &RTy, depth: usize) -> Option<Ty> {
        if depth > 16 {
            return None;
        }
        match t {
            RTy::Decl(d) => self.decl(d, &f.module, f.self_ty.as_deref()),
            RTy::SelfTy => {
                let st = f.self_ty.as_deref()?;
                let path = self.r.resolve(&f.module, Some(st), &["Self".to_string()]);
                if f.trait_default {
                    return Some(Ty::Trait(path));
                }
                // An impl for a type parameter or a wrapper of one (`impl<T: Source> Source for
                // Box<T>`): `self` may stand for anything. Another crate's named type is fine.
                let named_outside = self.outside(&path) && !PRELUDE_TYPES.contains(&path.as_str());
                (self.types.contains(st) || named_outside).then_some(Ty::P { path, args: vec![] })
            }
            RTy::Field(b, n) => {
                let Ty::P { mut path, .. } = self.ty(f, b, depth + 1)? else { return None };
                // Through `Deref` (`unit.pkg`, where `Unit` derefs to `UnitInner`).
                for _ in 0..4 {
                    if !path.starts_with("crate::") {
                        return None;
                    }
                    let short = last_seg(&path).to_string();
                    if let Some(found) = self.fields.get(&(short.clone(), n.clone())) {
                        let (m, d) = found.as_ref()?;
                        return self.decl(d, m, Some(&short));
                    }
                    let Ty::P { path: next, .. } = self.deref_of(&short)? else { return None };
                    path = next;
                }
                None
            }
            RTy::Ret(segs) => {
                let p = self.r.resolve(&f.module, f.self_ty.as_deref(), segs);
                let ts = fn_targets(self.k, &self.r.callable(p.clone()), self.by_type);
                if !ts.is_empty() {
                    return self.ret_of(&ts);
                }
                if !self.outside(&p) {
                    // A tuple struct of this crate made by its name (`ResetStderr(cmd)`).
                    let (m, name) = p.rsplit_once("::")?;
                    let is_struct = self.k.modules.get(m).is_some_and(|m| m.types.iter().any(|t| t.name == name && t.kind == "struct"));
                    return is_struct.then(|| Ty::P { path: p.clone(), args: vec![] });
                }
                if let Some((_, t)) = STD_RETURNS.iter().find(|(f, _)| *f == p) {
                    return Some(Ty::P { path: t.to_string(), args: vec![] });
                }
                // A std function of a module (`str::from_utf8`, `env::var`): some std type, not
                // one of the crate's, so `.unwrap()` on it is not the crate's `unwrap`. Not
                // the ones that hand back what they are given (`mem::take`, `ptr::read`).
                if let Some((module, _)) = p.rsplit_once("::") {
                    let std = matches!(p.split("::").next(), Some("std" | "core" | "alloc"));
                    let generic = ["mem", "ptr", "convert", "hint", "iter", "array", "any", "ops", "boxed", "rc", "sync", "cell"]
                        .contains(&last_seg(module));
                    if std && !generic && last_seg(module).starts_with(|c: char| c.is_ascii_lowercase()) {
                        return Some(Ty::ExtAny(Some("std".into())));
                    }
                }
                // `Type::new(..)`, `Type::parse(..)?`: a function of a type from outside the
                // crate is taken to return that type (generic ones: unknown arguments).
                let (ty, _) = p.rsplit_once("::")?;
                let short = last_seg(ty);
                if !short.starts_with(|c: char| c.is_ascii_uppercase()) {
                    return None;
                }
                let n = if SEQ_TYPES.contains(&short) || DEREF_TYPES.contains(&short) || short == "Option" {
                    1
                } else if MAP_TYPES.contains(&short) || short == "Result" {
                    2
                } else {
                    0
                };
                Some(Ty::P { path: ty.to_string(), args: vec![None; n] })
            }
            RTy::MRet(b, m) => self.method_ret(self.ty(f, b, depth + 1)?, m, 0),
            RTy::Unwrap(b) => match self.ty(f, b, depth + 1)? {
                Ty::P { path, args } if last_seg(&path) == "Option" || last_seg(&path).ends_with("Result") => {
                    args.into_iter().next().flatten()
                }
                Ty::P { args, .. } if !args.is_empty() => None,
                Ty::Iter(_) => None,
                other => Some(other),
            },
            RTy::Wrap(name, b) => Ty::wrap(name, self.ty(f, b, depth + 1)),
            RTy::Part(b, i) => match self.ty(f, b, depth + 1)? {
                Ty::P { path, args } if path == TUPLE => args.get(*i).cloned().flatten(),
                // A `Result`'s error type.
                Ty::P { path, args } if *i == 1 && last_seg(&path).ends_with("Result") => args.get(1).cloned().flatten(),
                _ => None,
            },
            RTy::Elem(b) => self.elem_of(self.ty(f, b, depth + 1)?, depth),
        }
    }

    /// What a `for` loop over a `bt` binds: a std collection's or iterator's item, or for a
    /// crate type that is an iterator, what its `next` returns in the `Option` (or that turns
    /// into one: its `into_iter`'s).
    fn elem_of(&self, bt: Ty, depth: usize) -> Option<Ty> {
        if depth > 16 {
            return None;
        }
        match bt {
            Ty::Iter(t) => Some(*t),
            // What a fallible std call gives is kept without its `Result` (`STD_RETURNS`):
            // the `file` of `File::open(p).and_then(|file| ..)` is the file.
            Ty::P { ref path, ref args }
                if args.is_empty() && ["std::fs::File", "std::fs::Metadata", "std::process::Child", "std::net::TcpStream", "std::fs::DirEntry"].contains(&path.as_str()) =>
            {
                Some(bt)
            }
            // `for entry in fs::read_dir(dir)?`: each is an `io::Result<DirEntry>`.
            Ty::P { ref path, .. } if path == "std::fs::ReadDir" => {
                Ty::wrap("Result", Some(Ty::P { path: "std::fs::DirEntry".into(), args: vec![] }))
            }
            Ty::P { ref path, .. } if path.starts_with("crate::") => {
                let short = last_seg(path).to_string();
                let ts = |m: &str| self.by_type.get(&(short.clone(), m.to_string())).cloned().unwrap_or_default();
                match self.ret_of(&ts("next")) {
                    Some(o @ Ty::P { .. }) if matches!(&o, Ty::P { path, .. } if last_seg(path) == "Option") => o.arg(0),
                    Some(_) => None,
                    None => self.elem_of(self.ret_of(&ts("into_iter"))?, depth + 1),
                }
            }
            Ty::P { ref path, .. } => {
                let short = last_seg(path);
                if MAP_TYPES.contains(&short) {
                    return Some(Ty::pair(&bt));
                }
                (SEQ_TYPES.contains(&short) || short == "Option" || short.ends_with("Result")).then(|| bt.arg(0)).flatten()
            }
            _ => None,
        }
    }

    /// What calling method `m` on a `bt` returns.
    fn method_ret(&self, bt: Ty, m: &str, depth: usize) -> Option<Ty> {
        if matches!(m, "clone" | "to_owned") {
            return Some(bt);
        }
        if let Ty::Iter(t) = &bt {
            if ITER_KEEP.contains(&m) {
                return Some(bt.clone());
            }
            return if ITER_ONE.contains(&m) { Ty::wrap("Option", Some((**t).clone())) } else { None };
        }
        if let Ty::P { path, .. } = &bt {
            // A raw pointer moved or cast is a pointer still.
            if path == "std::primitive::pointer" {
                let same = matches!(m, "add" | "sub" | "offset" | "byte_add" | "byte_sub" | "wrapping_add" | "wrapping_sub" | "wrapping_offset" | "cast_mut" | "cast_const");
                return if same { Some(bt.clone()) } else if m == "cast" { Some(Ty::P { path: path.clone(), args: vec![None] }) } else { None };
            }
            if STD_BUILDERS.iter().any(|(t, ms)| t == path && ms.contains(&m)) {
                return Some(bt.clone());
            }
            let short = last_seg(path);
            if matches!(short, "RefCell" | "Mutex" | "RwLock")
                && matches!(m, "borrow" | "borrow_mut" | "lock" | "read" | "write" | "get_mut")
            {
                return bt.arg(0);
            }
            let wrapper = short == "Option" || short.ends_with("Result");
            if wrapper
                && matches!(
                    m,
                    "as_ref" | "as_mut" | "as_deref" | "as_deref_mut" | "cloned" | "copied" | "take" | "ok" | "ok_or"
                        | "ok_or_else" | "context" | "with_context" | "map_err" | "or_else" | "or"
                )
            {
                return Some(bt.clone());
            }
            if SEQ_TYPES.contains(&short) || short == "Option" {
                if matches!(m, "iter" | "iter_mut" | "into_iter" | "drain") {
                    return Some(Ty::Iter(Box::new(bt.arg(0)?)));
                }
                if matches!(m, "first" | "last" | "get" | "get_mut" | "pop" | "pop_front" | "pop_back" | "front" | "back") {
                    return Ty::wrap("Option", bt.arg(0));
                }
            }
            if MAP_TYPES.contains(&short) {
                return match m {
                    "iter" | "iter_mut" | "into_iter" | "drain" => Some(Ty::Iter(Box::new(Ty::pair(&bt)))),
                    "keys" | "into_keys" => Some(Ty::Iter(Box::new(bt.arg(0)?))),
                    "values" | "values_mut" | "into_values" => Some(Ty::Iter(Box::new(bt.arg(1)?))),
                    "get" | "get_mut" | "remove" => Ty::wrap("Option", bt.arg(1)),
                    _ => None,
                };
            }
        }
        // On a type of this crate that has a method of that name, what it is declared to return.
        let own = matches!(&bt, Ty::P { path, .. } if path.starts_with("crate::") && self.methods_of(path, m).is_some());
        if GENERIC_RESULT_METHODS.contains(&m) && !own {
            return None;
        }
        match &bt {
            Ty::P { path, .. } if path.starts_with("crate::") => {
                match self.methods_of(path, m) {
                    Some(ts) => self.ret_of(&ts),
                    // An iterator's `into_iter` is itself (std's `impl<I: Iterator> IntoIterator for I`).
                    _ if m == "into_iter" && self.by_type.contains_key(&(last_seg(path).to_string(), "next".to_string())) => Some(bt.clone()),
                    // A method of what it derefs to (a type may deref to another of the same
                    // name, so only a few steps).
                    _ if depth < 4 => self.method_ret(self.deref_of(last_seg(path))?, m, depth + 1),
                    _ => None,
                }
            }
            Ty::P { path, args } if args.is_empty() && STD_RETURNS.iter().any(|(f, _)| f.strip_suffix(m).and_then(|p| p.strip_suffix("::")) == Some(path.as_str())) => {
                let (_, t) = STD_RETURNS.iter().find(|(f, _)| f.strip_suffix(m).and_then(|p| p.strip_suffix("::")) == Some(path.as_str()))?;
                Some(Ty::P { path: t.to_string(), args: vec![] })
            }
            // A dependency's method that returns its own type (a builder's setter).
            Ty::P { path, args } if args.is_empty() && self.outside(path) && self.self_ret.contains(&format!("{path}::{m}")) => Some(bt.clone()),
            Ty::P { path, args } if args.is_empty() && self.outside(path) => {
                self.ext_impls(m, None).is_empty().then(|| Ty::ExtAny(self.root_of(path)))
            }
            Ty::ExtAny(root) => self.ext_impls(m, None).is_empty().then(|| Ty::ExtAny(root.clone())),
            _ => None,
        }
    }

    /// Crate methods named `m` that a value of a type from outside the crate may have: trait
    /// impls for types that are not the crate's own (`impl Ext for git2::Repository`,
    /// `impl<T: Read> Ext for T`), provided trait methods, and impls for the type `short`.
    fn ext_impls(&self, m: &str, short: Option<&str>) -> Vec<String> {
        self.by_name
            .get(m)
            .into_iter()
            .flatten()
            .filter(|id| {
                let g = &self.k.fns[*id];
                let st = g.self_ty.as_deref().unwrap_or("");
                if g.trait_default || Some(st) == short {
                    return true;
                }
                if g.trait_impl.is_none() || self.types.contains(st) {
                    return false;
                }
                // The value's type is known by name: of the impls for types from outside the
                // crate, its own and those for every type.
                let Some(short) = short else {
                    // Some type of a dependency: an impl for every `P: Visitor` is its only if
                    // `Visitor`, a trait of this crate, is implemented for a type from outside.
                    return g.self_param.as_ref().is_none_or(|b| {
                        !self.traits.contains(b) || self.trait_impls.iter().any(|(t, ty)| t == b && !self.types.contains(ty))
                    });
                };
                match &g.self_param {
                    // `impl Ext for Repository` is not a method of a `GlobSetBuilder`.
                    None => impl_base(st) == short,
                    // `impl<P: Visitor> Visitor for &mut P`: of this type only if it is a
                    // `Visitor`, and a trait of this crate is implemented for an outside type
                    // only in this crate.
                    Some(b) => !self.traits.contains(b) || self.trait_impls.contains(&(b.clone(), short.to_string())),
                }
            })
            .cloned()
            .collect()
    }

    /// The dependency a path outside the crate is in, if there is a summary of it.
    fn root_of(&self, path: &str) -> Option<String> {
        let first = path.split("::").next()?;
        (path.contains("::") && first != "std" && self.roots.contains(first)).then(|| first.to_string())
    }

    fn outside_method(&self, path: &str, m: &str) -> Recv {
        if PURE_TRAIT_METHODS.contains(&m) {
            return Recv::Outside(None, None);
        }
        Recv::Outside(Some(format!("{path}::{m}")), self.root_of(path))
    }

    /// Summaries of the methods named `m` in dependency `root`, for a call on a value of that
    /// crate whose type is not known. Too many and they say nothing.
    pub(crate) fn methods_in(&self, root: &str, m: &str) -> &[String] {
        match self.ext_methods.get(&(root.to_string(), m.to_string())) {
            Some(v) if v.len() <= 8 => v,
            _ => &[],
        }
    }

    /// For std `Read`/`Write` method `m` called on what a crate function returns as a `dyn Read`
    /// or `dyn Write` (`self.stderr()`): whether it writes, and the types of the values that
    /// function returns, by branch (None: not known).
    fn io_returned(&self, f: &Func, t: &RTy, m: &str) -> Option<(bool, Option<Vec<String>>)> {
        const WRITE: &[&str] = &["write", "write_all", "write_fmt", "write_vectored", "flush"];
        const READ: &[&str] = &["read", "read_exact", "read_to_end", "read_to_string", "read_line", "read_until", "read_vectored", "fill_buf"];
        if !self.on {
            return None;
        }
        let RTy::MRet(b, gm) = t else { return None };
        let Some(Ty::Trait(p)) = self.ty(f, t, 0) else { return None };
        let write = match p.as_str() {
            "std::io::Write" if WRITE.contains(&m) => true,
            "std::io::Read" | "std::io::BufRead" if READ.contains(&m) => false,
            _ => return None,
        };
        Some((write, self.returned(f, b, gm, 0)))
    }

    /// The types of the values the crate functions method `m` on a `b` runs return, by branch,
    /// through the methods whose result they return.
    fn returned(&self, f: &Func, b: &RTy, m: &str, depth: usize) -> Option<Vec<String>> {
        let Recv::Fns(ts) = self.recv(f, b, m) else { return None };
        if ts.is_empty() || depth > 4 {
            return None;
        }
        let mut out = vec![];
        for g in &ts {
            let g = &self.k.fns[g];
            if g.rets.is_empty() {
                return None;
            }
            for (n, l, c) in &g.rets {
                if n == "?" {
                    return None;
                }
                let rt = g.ret_rtys.get(&(*l, *c))?;
                match (self.ty(g, rt, 0), rt) {
                    (Some(Ty::Trait(_)) | None, RTy::MRet(b2, m2)) => out.extend(self.returned(g, b2, m2, depth + 1)?),
                    (Some(t), _) => out.push(ty_text(&t)),
                    (None, _) => return None,
                }
            }
        }
        Some(out)
    }

    fn recv(&self, f: &Func, t: &RTy, m: &str) -> Recv {
        self.recv_ty(self.ty(f, t, 0), m, 0)
    }

    /// The methods named `m` of the crate's type at `path`: those of types with its name, and
    /// of that one type when it is among them (two `ClientBuilder`s in two modules).
    fn methods_of(&self, path: &str, m: &str) -> Option<Vec<String>> {
        let ts = self.by_type.get(&(last_seg(path).to_string(), m.to_string())).filter(|ts| !ts.is_empty())?;
        let exact = format!("{path}::{m}");
        let mine: Vec<String> = ts.iter().filter(|t| *t == &exact || t.strip_prefix(&exact).is_some_and(|r| r.starts_with('#'))).cloned().collect();
        Some(if mine.is_empty() { ts.clone() } else { mine })
    }

    fn recv_ty(&self, t: Option<Ty>, m: &str, depth: usize) -> Recv {
        match t {
            Some(Ty::P { path, .. }) if path.starts_with("crate::") => {
                match self.methods_of(&path, m) {
                    Some(ts) => Recv::Fns(ts),
                    // An iterator's `into_iter` returns it and runs nothing.
                    _ if m == "into_iter" && self.by_type.contains_key(&(last_seg(&path).to_string(), "next".to_string())) => Recv::Fns(vec![]),
                    // A method of what it derefs to.
                    _ => match self.deref_of(last_seg(&path)) {
                        Some(t) if depth < 4 => self.recv_ty(Some(t), m, depth + 1),
                        _ => Recv::Unknown,
                    },
                }
            }
            Some(Ty::Trait(path)) => {
                let short = last_seg(&path);
                let ts: Vec<String> = self
                    .by_name
                    .get(m)
                    .into_iter()
                    .flatten()
                    .filter(|id| {
                        let g = &self.k.fns[*id];
                        g.trait_impl.as_deref().is_some_and(|t| last_seg(t.split('<').next().unwrap_or(t)) == short)
                            || (g.trait_default && g.self_ty.as_deref() == Some(short))
                    })
                    .cloned()
                    .collect();
                if !ts.is_empty() {
                    Recv::Fns(ts)
                } else if self.outside(&path) {
                    self.outside_method(&path, m)
                } else {
                    Recv::Unknown
                }
            }
            // A std generic (`Mutex<Shell>`, `Vec<Unit>`): its own methods, as std's types that
            // deref to their argument are looked through (`DEREF_TYPES`). A dependency's
            // generic type may deref to its argument too: those stay unknown.
            Some(Ty::P { path, args }) if (args.is_empty() || self.is_std(&path)) && self.outside(&path) => {
                let ts = self.ext_impls(m, Some(last_seg(&path)));
                if !ts.is_empty() {
                    Recv::Fns(ts)
                } else {
                    self.outside_method(&path, m)
                }
            }
            Some(Ty::ExtAny(root)) => {
                let ts = self.ext_impls(m, None);
                if !ts.is_empty() {
                    Recv::Fns(ts)
                } else if PURE_TRAIT_METHODS.contains(&m) {
                    Recv::Outside(None, None)
                } else {
                    Recv::Outside(None, root)
                }
            }
            _ => Recv::Unknown,
        }
    }

    /// The trait a method call's receiver is known by (`d: &mut dyn Delegate`, or `d: &mut D`
    /// with `D: Delegate`), when the trait is this crate's, declares `m`, and no function of
    /// the crate is that method: not an implementation, not a default body.
    fn open_trait(&self, f: &Func, m: &str, line: usize, col: usize) -> Option<(String, bool)> {
        if !self.on {
            return None;
        }
        let Some(Ty::Trait(path)) = self.ty(f, f.recv_rtys.get(&(line, col))?, 0) else { return None };
        let short = last_seg(&path);
        if !path.starts_with("crate::") || !self.k.modules.values().any(|md| md.trait_fns.get(short).is_some_and(|fs| fs.contains(m))) {
            return None;
        }
        let implemented = self.by_name.get(m).into_iter().flatten().any(|id| {
            let g = &self.k.fns[id];
            g.trait_impl.as_deref().is_some_and(|t| last_seg(t.split('<').next().unwrap_or(t)) == short) || (g.trait_default && g.self_ty.as_deref() == Some(short))
        });
        let private = self.k.modules.values().filter(|md| md.trait_fns.contains_key(short)).all(|md| md.trait_private.contains(short));
        (!implemented).then(|| (short.to_string(), private))
    }

    /// The crate functions a method call can run without an index, and for a method of a
    /// type from outside the crate, where to look its effects up (see `Recv::Outside`).
    fn method_targets(
        &self,
        f: &Func,
        m: &str,
        line: usize,
        col: usize,
        on_self: bool,
        typed: bool,
    ) -> (Vec<String>, (Option<String>, Option<String>), bool, bool) {
        if let (true, Some(ty)) = (on_self, &f.self_ty) {
            if self.by_type.get(&(ty.clone(), m.to_string())).is_some_and(|v| !v.is_empty()) {
                // Of the types with that name, this impl's own (a struct `Parser` and a trait
                // `Parser` elsewhere both have a `parse`).
                let path = self.r.resolve(&f.module, Some(ty), &["Self".to_string()]);
                let own = self.methods_of(&path, m).unwrap_or_default();
                return (own, (None, None), false, true);
            }
        }
        if typed && self.on {
            if let Some(t) = f.recv_rtys.get(&(line, col)) {
                match self.recv(f, t, m) {
                    Recv::Fns(ts) => return (ts, (None, None), false, true),
                    Recv::Outside(p, root) => return (vec![], (p, root), false, true),
                    Recv::Unknown => {}
                }
            }
        }
        if COMMON_STD_METHODS.contains(&m) {
            return (vec![], (None, None), false, false);
        }
        // The last resort: every method of this crate with that name, if it takes as many
        // arguments as the call passes (`conn.execute(sql, params)` is not `Queue::execute(self, cx)`).
        let all = self.by_name.get(m).map(Vec::as_slice).unwrap_or_default();
        let argc = f.argc.get(&(line, col));
        let fit: Vec<String> = all.iter().filter(|t| argc.is_none_or(|a| self.k.fns[*t].n_params.is_none_or(|n| n == *a))).cloned().collect();
        if fit.is_empty() && !all.is_empty() {
            // None does: a method of a type from outside the crate.
            return (vec![], (None, None), false, true);
        }
        (fit, (None, None), true, false)
    }
}

/// Call resolution from a SCIP index.
struct Exact<'a> {
    ix: &'a scip::Index,
    /// Functions whose definition is in the index -> their document.
    covered: HashMap<String, usize>,
    /// Symbol -> the functions it defines (usually one).
    by_sym: HashMap<scip::Sym, Vec<String>>,
    /// The package names of the crate's functions in the index.
    own: BTreeSet<String>,
}

impl<'a> Exact<'a> {
    fn new(k: &Crate, ix: &'a scip::Index) -> Self {
        let mut covered = HashMap::new();
        let mut by_sym = HashMap::new();
        let mut docs: HashMap<&std::path::Path, Option<usize>> = HashMap::new();
        for f in k.fns.values() {
            let Some(file) = *docs.entry(f.file.as_path()).or_insert_with(|| ix.file_index(&k.rel(&f.file))) else { continue };
            let Some(sym) = ix.at(file, f.line, f.col, last_seg(&f.name)) else { continue };
            if !ix.defined_at(sym, file, f.line) {
                continue;
            }
            covered.insert(f.id.clone(), file);
            by_sym.entry(sym).or_insert_with(Vec::new).push(f.id.clone());
        }
        // A closure is in the index if the function it is written in is.
        for f in k.fns.values() {
            if let Some(&file) = f.owner.as_ref().and_then(|o| covered.get(o)) {
                covered.insert(f.id.clone(), file);
            }
        }
        let own = by_sym.keys().filter_map(|s| ix.path(*s)).filter_map(|p| p.split("::").next().map(String::from)).collect();
        Exact { ix, covered, by_sym, own }
    }

    /// The crate functions a symbol can run: the function itself, or for a
    /// trait method, every implementation of it in the crate.
    fn targets(&self, k: &Crate, sym: scip::Sym) -> Vec<String> {
        let direct = self.by_sym.get(&sym).cloned().unwrap_or_default();
        // A trait's provided method can be overridden: a call through the trait may run the
        // default or any override, so it also gets the implementations.
        if !direct.is_empty() && !direct.iter().any(|id| k.fns.get(id).is_some_and(|f| f.trait_default)) {
            return direct;
        }
        let mut out: Vec<String> =
            self.ix.implementations(sym).iter().filter_map(|s| self.by_sym.get(s)).flatten().cloned().collect();
        if out.is_empty() && !self.ix.defs(sym).is_empty() {
            // A trait method defined in this crate without relationship data:
            // match implementations by trait and method name.
            if let Some(owner) = self.ix.owner(sym) {
                let name = self.ix.name(sym);
                out = k
                    .fns
                    .values()
                    .filter(|f| {
                        f.trait_impl.as_deref().is_some_and(|t| last_seg(t.split('<').next().unwrap_or(t)) == owner)
                            && last_seg(&f.name) == name
                    })
                    .map(|f| f.id.clone())
                    .collect();
            }
        }
        out.extend(direct);
        out.sort();
        out.dedup();
        out
    }
}

/// `FNREACH_EVAL_RESOLUTION=1` with an index: how well method calls are linked without one,
/// against the index, by name only and with receiver types. Printed to stderr.
fn eval_resolution(k: &Crate, x: &Exact, g: &Guess) {
    #[derive(Default)]
    struct C {
        calls: usize,
        missed: usize,
        exact: usize,
        extra: usize,
        linked: usize,
    }
    let (mut crate_old, mut crate_new, mut ext_old, mut ext_new) = (C::default(), C::default(), C::default(), C::default());
    let mut misses: Vec<String> = vec![];
    for (id, &file) in &x.covered {
        let f = &k.fns[id];
        for (m, line, col, on_self) in &f.method_calls {
            let Some(sym) = x.ix.at(file, *line, *col, m) else { continue };
            let truth: BTreeSet<String> = x.targets(k, sym).into_iter().filter(|t| t != id).collect();
            for (typed, c_crate, c_ext) in [(false, &mut crate_old, &mut ext_old), (true, &mut crate_new, &mut ext_new)] {
                let got: BTreeSet<String> =
                    g.method_targets(f, m, *line, *col, *on_self, typed).0.into_iter().filter(|t| t != id).collect();
                let c = if truth.is_empty() { c_ext } else { c_crate };
                c.calls += 1;
                c.linked += usize::from(!got.is_empty());
                c.extra += got.difference(&truth).count();
                if !truth.is_subset(&got) {
                    c.missed += 1;
                    if typed && std::env::var_os("FNREACH_EVAL_MISSES").is_some() {
                        let had = g.method_targets(f, m, *line, *col, *on_self, false).0;
                        if truth.iter().all(|t| had.contains(t)) {
                            misses.push(format!("{}:{line} .{m}() {:?} -> {:?}", k.rel(&f.file), f.recv_rtys.get(&(*line, *col)), truth));
                        }
                    }
                }
                c.exact += usize::from(got == truth);
            }
        }
    }
    let row = |name: &str, c: &C| {
        eprintln!(
            "  {name:<26} {:>6} calls  {:>6} linked  {:>6} exact  {:>5} missed  {:>7} wrong targets",
            c.calls, c.linked, c.exact, c.missed, c.extra
        )
    };
    eprintln!("method calls the index resolves, linked without it:");
    row("crate method, by name", &crate_old);
    row("crate method, typed", &crate_new);
    row("outside method, by name", &ext_old);
    row("outside method, typed", &ext_new);
    for m in &misses {
        eprintln!("  newly missed: {m}");
    }
    if std::env::var_os("FNREACH_EVAL_WRONG").is_some() {
        let mut by: BTreeMap<(String, String), usize> = BTreeMap::new();
        for (id, &file) in &x.covered {
            let f = &k.fns[id];
            for (m, line, col, on_self) in &f.method_calls {
                let Some(sym) = x.ix.at(file, *line, *col, m) else { continue };
                let truth: BTreeSet<String> = x.targets(k, sym).into_iter().collect();
                let got = g.method_targets(f, m, *line, *col, *on_self, true).0;
                let n = got.iter().filter(|t| !truth.contains(*t) && *t != id).count();
                if n > 0 {
                    let kind = match f.recv_rtys.get(&(*line, *col)) {
                        None => "no receiver type".to_string(),
                        Some(t) => format!("{:?}", g.ty(f, t, 0).map(|t| match t {
                            Ty::P { path, .. } => if path.starts_with("crate::") { "crate type" } else if g.outside(&path) { "outside type" } else { "unresolved type" },
                            Ty::Trait(_) => "trait",
                            Ty::Iter(_) => "iterator",
                            Ty::ExtAny(_) => "outside, any",
                        })),
                    };
                    if std::env::var("FNREACH_EVAL_SHOW").is_ok_and(|v| &v == m) && (kind == "None" || kind == "no receiver type") {
                        eprintln!("  show: {}:{line} {:?}", k.rel(&f.file), f.recv_rtys.get(&(*line, *col)));
                    }
                    *by.entry((m.clone(), kind)).or_default() += n;
                }
            }
        }
        let mut v: Vec<_> = by.into_iter().collect();
        v.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        for ((m, kind), n) in v.iter().take(40) {
            eprintln!("  wrong: {n:>5} .{m}()  [{kind}]");
        }
    }
}

/// A resolved path names crate functions if it is a function id, or ends in
/// `Type::method` for a crate type (impl blocks may live in another module).
fn fn_targets(k: &Crate, p: &str, by_type: &BTreeMap<(String, String), Vec<String>>) -> Vec<String> {
    // A function written once per `cfg` (`dup`, `dup#2`): each of them.
    let with_variants = |id: String| -> Vec<String> {
        let mut out = vec![id.clone()];
        let mut n = 2;
        while k.fns.contains_key(&format!("{id}#{n}")) {
            out.push(format!("{id}#{n}"));
            n += 1;
        }
        out
    };
    if k.fns.contains_key(p) {
        return with_variants(p.to_string());
    }
    let segs: Vec<&str> = p.split("::").collect();
    // `mod connect; pub use connect::connect;`: the path names the module, the call its function.
    if let Some(last) = segs.last() {
        let inner = format!("{p}::{last}");
        if k.fns.contains_key(&inner) {
            return with_variants(inner);
        }
    }
    if segs.len() >= 2 && (segs[0] == "crate" || segs.len() == 2) {
        let key = (segs[segs.len() - 2].to_string(), segs[segs.len() - 1].to_string());
        if let Some(v) = by_type.get(&key) {
            return v.clone();
        }
    }
    // `Command::resolve(..)` where the crate implements a trait of its own for a type of
    // another crate (`impl CommandExt for Command`): that function, not one of the type's.
    if segs.len() >= 3 && segs[0] != "crate" {
        let key = (segs[segs.len() - 2].to_string(), segs[segs.len() - 1].to_string());
        if let Some(v) = by_type.get(&key) {
            let own_type = || k.modules.values().any(|m| m.types.iter().any(|t| t.name == key.0));
            let v: Vec<String> = v.iter().filter(|id| k.fns[*id].trait_impl.is_some()).cloned().collect();
            if !v.is_empty() && !own_type() {
                return v;
            }
        }
    }
    vec![]
}

/// Name resolution without a compiler: follows `use`, `pub use` re-exports,
/// glob imports (`use super::*`), `self`/`super`/`Self` and child modules.
struct Resolver<'a> {
    k: &'a Crate,
    cache: RefCell<HashMap<(String, String), Option<Segs>>>,
}

const MAX_DEPTH: usize = 12;

impl<'a> Resolver<'a> {
    fn new(k: &'a Crate) -> Self {
        Resolver { k, cache: RefCell::new(HashMap::new()) }
    }

    /// The absolute path a path expression in `module` refers to; external
    /// paths come back as written (with `core::`/`alloc::` mapped to `std::`).
    fn resolve(&self, module: &str, self_ty: Option<&str>, segs: &[String]) -> String {
        if segs.is_empty() {
            return String::new();
        }
        let msegs = split(module);
        let rest = &segs[1..];
        let abs = match segs[0].as_str() {
            "crate" => Some(segs.to_vec()),
            "self" => Some(cat(msegs, rest)),
            "super" => {
                let n = segs.iter().take_while(|s| *s == "super").count();
                Some(cat(up(msegs, n), &segs[n..]))
            }
            "Self" => self_ty.map(|t| {
                let base = self.name(module, t, 0).unwrap_or_else(|| cat(msegs.clone(), &[t.to_string()]));
                cat(base, rest)
            }),
            first => self.name(module, first, 0).map(|p| cat(p, rest)),
        };
        match abs {
            Some(a) => norm_std(self.canon(a, 0).join("::")),
            None => norm_std(segs.join("::")),
        }
    }

    /// What a path means under the other `cfg`s, when its first name is imported once per
    /// `cfg` in `module` (`Module::uses_alt`).
    fn alt_paths(&self, module: &str, self_ty: Option<&str>, segs: &[String]) -> Vec<String> {
        let Some(alts) = segs.first().and_then(|s| self.k.modules.get(module)?.uses_alt.get(s)) else { return vec![] };
        alts.iter()
            .map(|a| {
                let _ = self_ty;
                let base = self.canon(self.absolutize(module, a), 0);
                norm_std(self.canon(cat(base, &segs[1..]), 0).join("::"))
            })
            .collect()
    }

    /// A called path that names a module: the function of that name its parent imports, if
    /// any (`pub mod fetch { .. }` next to `pub use utils::fetch;`, called as `git::fetch(..)`).
    fn callable(&self, p: String) -> String {
        if !self.k.modules.contains_key(&p) {
            return p;
        }
        let Some((parent, last)) = p.rsplit_once("::") else { return p };
        match self.k.modules.get(parent).and_then(|m| m.uses.get(last)) {
            Some(u) => self.canon(self.absolutize(parent, u), 0).join("::"),
            None => p,
        }
    }

    /// Absolute path of the item `name` as seen from `module`.
    fn name(&self, module: &str, name: &str, depth: usize) -> Option<Segs> {
        if depth > MAX_DEPTH {
            return None;
        }
        let key = (module.to_string(), name.to_string());
        if let Some(hit) = self.cache.borrow().get(&key) {
            return hit.clone();
        }
        let r = self.name_uncached(module, name, depth);
        self.cache.borrow_mut().insert(key, r.clone());
        r
    }

    fn name_uncached(&self, module: &str, name: &str, depth: usize) -> Option<Segs> {
        let k = self.k;
        let m = k.modules.get(module)?;
        let local = format!("{module}::{name}");
        // A module and an import of the same name are `cfg` alternatives: the import (see `canon`).
        let module_only = k.modules.contains_key(&local) && m.uses.get(name).is_some_and(|u| std_module(u));
        if k.fns.contains_key(&local) || (k.modules.contains_key(&local) && !module_only) || m.types.iter().any(|t| t.name == name) {
            return Some(split(&local));
        }
        if let Some(u) = m.uses.get(name) {
            return Some(self.canon(self.absolutize(module, u), depth + 1));
        }
        for g in &m.globs {
            let gm = self.canon(self.absolutize(module, g), depth + 1).join("::");
            // `use std::io::prelude::*`: the I/O traits.
            if matches!(gm.as_str(), "std::io::prelude" | "std::io") && ["Read", "Write", "BufRead", "Seek"].contains(&name) {
                return Some(split(&format!("std::io::{name}")));
            }
            if gm != module && k.modules.contains_key(&gm) {
                if let Some(r) = self.name(&gm, name, depth + 1) {
                    return Some(r);
                }
            }
        }
        None
    }

    /// Rewrite a `crate::` path so each segment is where the item really is
    /// (through re-exports): `crate::Foo::new` -> `crate::foo::Foo::new`.
    fn canon(&self, segs: Segs, depth: usize) -> Segs {
        if segs.first().map(String::as_str) != Some("crate") || depth > MAX_DEPTH {
            return segs;
        }
        let mut cur = "crate".to_string();
        for (i, s) in segs.iter().enumerate().skip(1) {
            let child = format!("{cur}::{s}");
            // A module and an import of a std module of the same name are `cfg` alternatives
            // (`mod imp` without std, `use std::io as imp` with it): the import, the usual build.
            // (`mod run; pub use run::run;` is not one: a module and a function.)
            let imported = self.k.modules.get(&cur).and_then(|m| m.uses.get(s)).is_some_and(|u| std_module(u));
            if self.k.modules.contains_key(&child) && !imported {
                cur = child;
                continue;
            }
            return match self.name(&cur, s, depth + 1) {
                Some(r) if self.k.modules.contains_key(&r.join("::")) => {
                    let mut out = r;
                    out.extend_from_slice(&segs[i + 1..]);
                    self.canon(out, depth + 1)
                }
                Some(r) => cat(r, &segs[i + 1..]),
                None => cat(split(&cur), &segs[i..]),
            };
        }
        split(&cur)
    }

    /// Make a `use` path absolute: `self::`/`super::` and 2018-style paths
    /// that start with a child module become `crate::...`.
    fn absolutize(&self, module: &str, u: &[String]) -> Segs {
        let msegs = split(module);
        match u.first().map(String::as_str) {
            Some("crate") => u.to_vec(),
            Some("self") => cat(msegs, &u[1..]),
            Some("super") => {
                let n = u.iter().take_while(|s| *s == "super").count();
                cat(up(msegs, n), &u[n..])
            }
            Some(f) if self.k.modules.contains_key(&format!("{module}::{f}")) => cat(msegs, u),
            _ => u.to_vec(),
        }
    }
}

fn split(p: &str) -> Segs {
    p.split("::").map(String::from).collect()
}

fn cat(mut a: Segs, b: &[String]) -> Segs {
    a.extend_from_slice(b);
    a
}

fn up(mut a: Segs, n: usize) -> Segs {
    for _ in 0..n {
        if a.len() > 1 {
            a.pop();
        }
    }
    a
}

fn norm_std(p: String) -> String {
    match p.strip_prefix("core::").or_else(|| p.strip_prefix("alloc::")) {
        Some(r) => format!("std::{r}"),
        None => p,
    }
}

fn match_rule(rules: &[(String, String)], path: &str) -> Option<String> {
    // `fs::read_dir(p).map_err(..)`, `File::open(p).ok()`: the call that made the value has
    // the effect, and these are `Result`'s and `Option`'s.
    if let Some((ty, m)) = path.rsplit_once("::") {
        if path.starts_with("std::") && WRAPPER_METHODS.contains(&m) && last_seg(ty).starts_with(|c: char| c.is_ascii_uppercase()) {
            return None;
        }
    }
    rules
        .iter()
        .filter(|(prefix, _)| {
            path == prefix
                || path.starts_with(&format!("{prefix}::"))
                // `git_repository_open*`: the rest of the name.
                || prefix.strip_suffix('*').is_some_and(|p| path.starts_with(p) && !path[p.len()..].contains("::"))
        })
        .max_by_key(|(prefix, _)| prefix.len())
        .filter(|(_, e)| !e.is_empty())
        .map(|(_, e)| e.clone())
}

/// An `extern "C" fn`: kept as a value, it is a callback for C code.
pub fn for_c(f: &Func) -> bool {
    f.sig_norm.contains("extern ")
}

/// The types a function takes and returns, from its signature as tokens
/// (`pub fn exec (gctx : & mut GlobalContext , args : & ArgMatches) -> CliResult`):
/// `& mut GlobalContext , & ArgMatches -> CliResult`.
fn sig_shape(sig: &str) -> (String, String) {
    let Some(start) = sig.find(" fn ").map(|i| i + 4).or_else(|| sig.starts_with("fn ").then_some(3)) else { return (sig.to_string(), String::new()) };
    let rest = &sig[start..];
    let (mut depth, mut open) = (0i32, None);
    for (i, c) in rest.char_indices() {
        match c {
            '<' => depth += 1,
            '>' if !rest[..i].ends_with('-') => depth -= 1,
            '(' if depth == 0 => {
                open = Some(i);
                break;
            }
            _ => {}
        }
    }
    let Some(open) = open else { return (sig.to_string(), String::new()) };
    let (mut d, mut close, mut parts, mut from) = (0i32, rest.len(), vec![], open + 1);
    for (i, c) in rest[open..].char_indices().map(|(i, c)| (i + open, c)) {
        match c {
            '(' | '[' | '<' => d += 1,
            '>' if rest[..i].ends_with('-') => {}
            ')' | ']' | '>' => {
                d -= 1;
                if d == 0 {
                    close = i;
                    parts.push(&rest[from..i]);
                    break;
                }
            }
            ',' if d == 1 => {
                parts.push(&rest[from..i]);
                from = i + 1;
            }
            _ => {}
        }
    }
    let tys: Vec<String> = parts
        .iter()
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .map(|p| if p.ends_with("self") { "self".to_string() } else { crate::parse::ty_norm(p.split_once(" : ").map_or(p, |(_, t)| t.trim())) })
        .collect();
    let ret = rest.get(close + 1..).unwrap_or("").split(" where ").next().unwrap_or("").trim();
    (tys.join(" , "), crate::parse::ty_norm(ret))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn star_rules_match_the_rest_of_a_name() {
        let rules: Vec<(String, String)> = RULES.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        let m = |p: &str| match_rule(&rules, p);
        assert_eq!(m("libgit2_sys::git_repository_open_ext").as_deref(), Some("fs.read"));
        assert_eq!(m("libgit2_sys::git_reference_iterator_free"), None);
        assert_eq!(m("libgit2_sys::git_clone").as_deref(), Some("net+fs.write"));
        assert_eq!(m("libgit2_sys::git_clone_options_init"), None);
        assert_eq!(m("libgit2_sys::git_oid_fromstr"), None);
    }

    #[test]
    fn longest_rule_wins_per_segment() {
        let rules: Vec<(String, String)> = RULES.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        assert_eq!(match_rule(&rules, "std::fs::read_to_string").as_deref(), Some("fs.read"));
        assert_eq!(match_rule(&rules, "std::fs::OpenOptions::new").as_deref(), Some("fs.write"));
        assert_eq!(match_rule(&rules, "std::fs::set_permissions").as_deref(), Some("fs.write"));
        assert_eq!(match_rule(&rules, "std::fs::File::set_times").as_deref(), Some("fs.write"));
        assert_eq!(match_rule(&rules, "std::fs::FileTimes::new"), None);
        assert_eq!(match_rule(&rules, "std::fs::Metadata::len"), None);
        assert_eq!(match_rule(&rules, "std::fs::File::sync_all").as_deref(), Some("fs"));
        assert_eq!(match_rule(&rules, "std::fsx::read"), None);
        assert_eq!(match_rule(&rules, "std::env::args").as_deref(), Some("env"));
        assert_eq!(match_rule(&rules, "std::process::Command::new").as_deref(), Some("process"));
        assert_eq!(match_rule(&rules, "std::process::id"), None);
        assert_eq!(match_rule(&rules, "std::process::Stdio::piped"), None);
        assert_eq!(match_rule(&rules, "std::process::exit").as_deref(), Some("process"));
        let mut exact = rules.clone();
        exact.extend(EXACT_RULES.iter().map(|(a, b)| (a.to_string(), b.to_string())));
        assert_eq!(match_rule(&exact, "std::process::Command::new"), None);
        assert_eq!(match_rule(&exact, "std::process::ExitStatus::code"), None);
        assert_eq!(match_rule(&exact, "std::process::Command::status").as_deref(), Some("process"));
        assert_eq!(match_rule(&exact, "std::fs::OpenOptions::new"), None);
        assert_eq!(match_rule(&exact, "std::fs::OpenOptions::create").as_deref(), Some("fs.write"));
    }

    /// Without an index, a method call goes to the receiver's type's method when syntax says
    /// what the type is, and to every crate method of that name only when it does not.
    #[test]
    fn features_leave_out_disabled_code() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-features-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]
name = \"demo\"
version = \"0.1.0\"
").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"
#[cfg(feature = "b")]
mod debug;
pub fn on(x: u8) {
    #[cfg(feature = "b")]
    std::fs::write("x", "").ok();
    helper();
    match x {
        #[cfg(feature = "b")]
        1 => { std::env::var("X").ok(); }
        _ => {}
    }
}
#[cfg(feature = "a")]
fn helper() { std::fs::read("x").ok(); }
#[cfg(feature = "b")]
fn helper() { std::net::TcpStream::connect("h:1").ok(); }
#[cfg(any(feature = "b", unix))]
pub fn maybe() { std::process::Command::new("x").spawn().ok(); }
#[cfg(all(feature = "b", unix))]
pub fn never() {}
#[cfg(not(feature = "a"))]
pub fn not_a() {}
pub struct S;
impl S {
    #[cfg(feature = "b")]
    pub fn gone(&self) {}
}
"#,
        )
        .unwrap();
        let feats: BTreeSet<String> = ["a".to_string()].into();
        let mut k = crate::parse::load_crate_with(&dir, Some(&feats)).unwrap();
        let all = crate::parse::load_crate(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        analyze(&mut k, &BTreeMap::new(), None, &Default::default());
        assert_eq!(k.fns["crate::on"].effects.keys().collect::<Vec<_>>(), ["fs.read"]);
        assert!(k.fns.contains_key("crate::maybe"));
        for f in ["never", "not_a", "S::gone"] {
            assert!(!k.fns.contains_key(&format!("crate::{f}")), "{f}");
        }
        assert!(!k.modules.contains_key("crate::debug") && k.warnings.is_empty(), "{:?}", k.warnings);
        // Without features, nothing is left out.
        assert!(all.fns.contains_key("crate::never") && all.fns.contains_key("crate::S::gone"));
    }

    #[test]
    fn stored_closures_are_followed() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-closures-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]
name = \"demo\"
version = \"0.1.0\"
").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"
pub struct Work { inner: Box<dyn FnOnce(u8) -> u8 + Send> }
impl Work {
    pub fn new<F: FnOnce(u8) -> u8 + Send + 'static>(f: F) -> Work { Work { inner: Box::new(f) } }
    pub fn call(self, x: u8) -> u8 { (self.inner)(x) }
}
pub struct Job { work: Work }
impl Job { pub fn run(self) -> u8 { self.work.call(1) } }
pub fn build() -> Work { Work::new(move |x| { std::fs::write("out", "").ok(); x }) }
pub fn spawn() -> Work {
    Work::new(|x| { std::process::Command::new("rustc").spawn().ok(); x })
}
pub struct Hooks { all: Vec<Box<dyn Fn()>>, done: Option<Box<dyn Fn()>>, n: u8 }
impl Hooks {
    pub fn add(&mut self) { self.all.push(Box::new(|| { std::env::var("A").ok(); })); }
    pub fn finish(&mut self) { self.done = Some(Box::new(|| { println!("done"); })); }
    pub fn fire(&self) { for h in &self.all { h(); } }
    pub fn end(&self) { if let Some(d) = &self.done { d(); } }
    pub fn count(&self) -> u8 { self.n }
}
pub fn local() { let v = vec![1u8]; v.iter().for_each(|_| { std::fs::read("x").ok(); }); }
pub fn nested() { let f = || { let g = || { std::env::set_var("B", "1"); }; g(); }; f(); }
pub fn open(p: &str, create: bool) -> Option<Vec<u8>> {
    std::fs::read(p).ok().or_else(|| { if create { std::fs::create_dir_all(p).ok(); } None })
}
pub fn open_ro(p: &str) { open(p, false); }
pub struct Walk { filter: Option<Box<dyn Fn(u8) -> bool>>, log: Box<dyn Fn()> }
impl Walk {
    pub fn new() -> Walk { Walk { filter: None, log: Box::new(|| { eprintln!("x"); }) } }
    pub fn filter_entry(&mut self, f: impl Fn(u8) -> bool + 'static) { self.filter = Some(Box::new(f)); }
    pub fn step(&self) -> bool { if let Some(f) = &self.filter { f(1) } else { true } }
    pub fn note(&self) { (self.log)() }
}
pub struct Queue;
impl Queue { pub fn execute(&self, n: u8) { std::fs::write("q", [n]).ok(); } }
pub fn two_args(c: &Conn) { c.execute("sql", 1); }
pub struct Sig { on: Box<dyn Fn()> }
impl Sig {
    pub fn new() -> Sig { Sig { on: Box::new(|| { eprintln!("s"); }) } }
    pub fn swap(&mut self) { self.on = made(); }
    pub fn fire(&self) { (self.on)() }
}
pub fn made() -> Box<dyn Fn()> { unimplemented!() }
pub fn one_arg(c: &Conn) { c.execute(1); }
"#,
        )
        .unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        analyze(&mut k, &BTreeMap::new(), None, &Default::default());
        let fx = |id: &str| -> Vec<String> {
            let f = &k.fns[&format!("crate::{id}")];
            f.effects.keys().map(|e| if f.unsure.contains(e) { format!("{e}?") } else { e.clone() }).collect()
        };
        // A field that only a parameter is put in holds the caller's closure: calling it is
        // not the closure written into another field of the struct, and not an unknown.
        let step = &k.fns["crate::Walk::step"];
        assert!(fx("Walk::step").is_empty() && step.unknown.is_empty() && step.holes.is_empty(), "{:?} {:?}", step.effects, step.unknown);
        assert_eq!(step.given_calls.len(), 1);
        assert_eq!((step.given_calls[0].1.as_str(), &step.given_calls[0].2), ("filter", &vec!["crate::Walk::filter_entry".to_string()]));
        assert_eq!(fx("Walk::note"), ["stderr"]);
        assert!(k.fns["crate::Walk::note"].holes.is_empty());
        // A field that also gets what a call returned: the closure written into it is
        // followed, and the call is still not fully known.
        let fire = &k.fns["crate::Sig::fire"];
        assert_eq!(fx("Sig::fire"), ["stderr"]);
        assert!(fire.holes.iter().any(|h| h.what.contains("besides the closures")), "{:?}", fire.holes.iter().map(|h| &h.what).collect::<Vec<_>>());
        assert!(fire.unknown.contains_key("fs.write"), "{:?}", fire.unknown);
        // A link by name needs as many arguments as the method takes.
        assert!(fx("two_args").is_empty());
        assert_eq!(fx("one_arg"), ["fs.write?"]);
        // The creator of a closure keeps its effects, but only as possible ones when the
        // closure is handed to a function that may call it later (or never).
        assert_eq!(fx("build"), ["fs.write?"]);
        assert_eq!(fx("local"), ["fs.read"]);
        assert_eq!(fx("nested"), ["env"]);
        // A call through the field runs one of the closures handed to `Work`.
        assert_eq!(fx("Work::call"), ["fs.write?", "process?"]);
        assert_eq!(fx("Job::run"), ["fs.write?", "process?"]);
        // Pushed into a field, assigned to one: which field is not followed.
        assert_eq!(fx("Hooks::fire"), ["env?", "stdout?"]);
        assert_eq!(fx("Hooks::end"), ["env?", "stdout?"]);
        assert!(fx("Hooks::count").is_empty());
        // A closure's `if create` tests its function's parameter: `open(p, false)` creates nothing.
        assert_eq!(fx("open"), ["fs.read", "fs.write"]);
        assert_eq!(fx("open_ro"), ["fs.read"]);
        // Closures are functions of their own, but not listed as the module's.
        assert!(k.fns.contains_key("crate::build::{closure@9}"));
        assert!(k.modules["crate"].fns.iter().all(|f| !f.contains("{closure")));
        let listing = crate::render::in_file(&k, "src/lib.rs", None).unwrap();
        assert!(!listing.contains("{closure"), "{listing}");
    }

    #[test]
    fn receiver_types_pick_the_method() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-recv-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"
use std::collections::HashMap;
use std::ops::Deref;
pub struct Disk;
pub struct Net;
impl Disk { pub fn name(&self) -> String { std::fs::read_to_string("n").unwrap_or_default() } }
impl Net { pub fn name(&self) -> String { std::net::TcpStream::connect("h:1").ok(); String::new() } }
pub struct Inner { pub disk: Disk }
pub struct Outer(Inner);
impl Deref for Outer { type Target = Inner; fn deref(&self) -> &Inner { &self.0 } }
pub struct Reg { by: HashMap<String, Disk> }
pub fn param(d: &Disk) { d.name(); }
pub fn looped(v: Vec<Disk>) { for d in &v { d.name(); } }
pub fn closure(v: &[Disk]) { v.iter().for_each(|d| { d.name(); }); }
pub fn field_through_deref(o: &Outer) { o.disk.name(); }
pub fn map_values(r: &Reg) { for d in r.by.values() { d.name(); } }
pub fn sorted(mut v: Vec<Disk>) { v.sort_by(|a, b| a.name().cmp(&b.name())); }
pub fn outside(p: &std::path::Path, a: std::net::SocketAddr) { p.display(); let s = String::new(); s.len(); a.to_string(); }
pub fn untyped(x: impl Sized) { let y = make(x); y.name(); }
fn make<T>(_: T) -> T { todo!() }
pub struct Selfish;
impl Deref for Selfish { type Target = Selfish; fn deref(&self) -> &Selfish { self } }
pub fn deref_loop(s: &Selfish) { s.missing().other(); s.gone.name(); }
pub mod git {
    pub use self::utils::fetch;
    mod utils { pub fn fetch() { std::fs::read("x").ok(); } }
    pub mod fetch { pub struct Kind; }
}
pub fn module_and_fn() { git::fetch(); }
type Disks = HashMap<String, Disk>;
type Res<T> = Result<T, String>;
fn get_disk() -> Res<Disk> { todo!() }
pub fn aliased(m: &Disks) { if let Some(d) = m.get("a") { d.name(); } }
pub fn let_else() { let Ok(d) = get_disk() else { return }; d.name(); }
pub fn matched(o: Option<Disk>) { match o { Some(d) => { d.name(); } None => {} } }
pub fn if_let_scope(d: &Net, o: Option<Disk>) { if let Some(d) = o { d.name(); } d.name(); }
pub struct Locker;
impl Locker { pub fn try_lock(&self) { std::fs::write("l", "").ok(); } }
pub struct Ctx { shell: std::sync::Mutex<Disk>, all: Vec<Disk> }
pub fn guarded(c: &Ctx) { let _ = c.shell.try_lock(); c.all.len(); }
pub fn open_ro(p: &std::path::Path) { std::fs::OpenOptions::new().read(true).open(p).ok(); }
pub fn open_rw(p: &std::path::Path) { std::fs::OpenOptions::new().read(true).create(true).open(p).ok(); }
pub fn open_opts(p: &std::path::Path) { let mut o = std::fs::File::options(); o.append(true); o.open(p).ok(); }
pub fn open_passed(p: &std::path::Path) { open_with(p, std::fs::OpenOptions::new().read(true)); }
fn open_with(p: &std::path::Path, o: &std::fs::OpenOptions) { o.open(p).ok(); }
pub fn map_pairs(m: &Disks) { for (_k, d) in m { d.name(); } }
pub fn map_closure(m: &Disks) { m.iter().for_each(|(_, d)| { d.name(); }); }
pub fn dep_loop(l: Option<&dep::Lints>) { let Some(l) = l else { return }; for (_t, ls) in l { for (_n, x) in ls { x.name(); } } }
pub fn dep_alias(l: &dep::Lints) { if let Some(t) = l.get("rust") { if let Some(x) = t.get("a") { x.name(); } } }
"#,
        )
        .unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        // A dependency's aliases, as its summary gives them: `dep::Lints` is a map of maps of
        // `dep::Lint`, a type of `dep` (which has no effects).
        let mut ext = Extern::new();
        ext.insert("type dep::Lints".into(), vec![(String::new(), "BTreeMap<String, dep::Tool>".into(), false)]);
        ext.insert("type dep::Tool".into(), vec![(String::new(), "std::collections::BTreeMap<String, dep::Lint>".into(), false)]);
        ext.insert("crate dep".into(), vec![]);
        analyze(&mut k, &BTreeMap::new(), None, &ext);
        let _ = std::fs::remove_dir_all(&dir);
        let effects = |f: &str| k.fns[&format!("crate::{f}")].effects.keys().cloned().collect::<Vec<_>>();
        // `dep::Lint::name` is not one of the crate's `name` methods.
        assert!(effects("dep_alias").is_empty() && effects("dep_loop").is_empty());
        // `Mutex<Disk>::try_lock` is std's, not `Locker::try_lock`.
        assert!(effects("guarded").is_empty());
        // An `OpenOptions` writes only when a write mode is set on it.
        assert_eq!(effects("open_ro"), ["fs.read"]);
        assert_eq!(effects("open_passed"), ["fs.read"]);
        assert_eq!(effects("open_rw"), ["fs.read", "fs.write"]);
        assert_eq!(effects("open_opts"), ["fs.read", "fs.write"]);
        // The `d` bound by `if let` is not the parameter `d` after the `if`.
        assert_eq!(effects("if_let_scope"), ["fs.read", "net"]);
        for f in ["aliased", "let_else", "matched", "map_pairs", "map_closure"] {
            assert_eq!(effects(f), ["fs.read"], "{f}");
        }
        for f in ["param", "looped", "closure", "field_through_deref", "map_values", "sorted", "module_and_fn"] {
            assert_eq!(effects(f), ["fs.read"], "{f}");
        }
        assert!(effects("outside").is_empty());
        // `y`'s type is not written anywhere: both `name` methods.
        assert_eq!(effects("untyped"), ["fs.read", "net"]);
    }

    #[test]
    fn writers_returned_behind_dyn_and_impls_macros_write() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-dyn-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"
use std::io::prelude::*;
pub enum Out { Stream { err: std::io::Stderr }, Buf(Vec<u8>), Other(Box<dyn Write>) }
pub struct Plain { pub err: std::io::Stderr }
impl Out {
    fn stderr(&mut self) -> &mut dyn Write { match self { Out::Stream { err } => err, Out::Buf(b) => b, Out::Other(w) => w } }
    pub fn warn(&mut self) { self.stderr().write_all(b"w").ok(); }
}
impl Plain {
    fn stderr(&mut self) -> &mut dyn Write { &mut self.err }
    pub fn warn(&mut self) { self.stderr().write_all(b"w").ok(); }
}
trait Run { fn run(&self); }
macro_rules! runner { ($name:ident) => { pub struct $name; impl Run for $name { fn run(&self) { std::fs::write("x", "").ok(); } } }; }
runner!(A);
pub struct Holder { r: Box<dyn Run> }
pub fn go(h: Holder) { h.r.run(); }
pub unsafe fn same(x: *const u8, y: *const u8) -> bool { x.read() == y.cast::<u8>().read() }
"#,
        )
        .unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        analyze(&mut k, &BTreeMap::new(), None, &Extern::new());
        let f = |n: &str| &k.fns[&format!("crate::{n}")];
        // One writer: certain. Three: possible, and the boxed one is not known.
        assert!(f("Plain::warn").effects.contains_key("stderr") && !f("Plain::warn").unsure.contains("stderr"));
        let w = f("Out::warn");
        assert!(w.effects.contains_key("stderr") && w.unsure.contains("stderr"), "{:?}", w.effects.keys().collect::<Vec<_>>());
        assert!(w.unknown.contains_key("fs.write"), "{:?}", w.unknown.keys().collect::<Vec<_>>());
        // The impl a macro writes is read.
        assert!(f("go").effects.contains_key("fs.write"), "{:?} {:?}", f("go").effects.keys().collect::<Vec<_>>(), f("go").unknown.keys().collect::<Vec<_>>());
        // A raw pointer's `read` reads memory, not a file.
        assert!(f("same").unknown.is_empty() && !f("same").effects.contains_key("fs.read"), "{:?}", f("same").unknown.keys().collect::<Vec<_>>());
    }

    #[test]
    fn a_writer_handed_in_is_the_callers() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-iop-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"
use std::io::Write;
fn emit<W: Write>(w: &mut W, s: &str) { w.write_all(s.as_bytes()).ok(); }
fn line(out: &mut dyn Write) { writeln!(out, "x").ok(); }
fn render(w: &mut impl Write) { emit(w, "a"); }
pub fn to_err() { let mut e = std::io::stderr(); render(&mut e); }
pub fn to_buf() { let mut v: Vec<u8> = Vec::new(); render(&mut v); }
pub fn to_file(f: &mut std::fs::File) { line(f); }
pub fn direct() { let mut f = std::fs::File::create("x").unwrap(); write!(f, "y").ok(); }
pub fn mine(w: &mut dyn Write) { render(w); }
"#,
        )
        .unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        analyze(&mut k, &BTreeMap::new(), None, &Extern::new());
        let f = |n: &str| &k.fns[&format!("crate::{n}")];
        let keys = |n: &str| (f(n).effects.keys().cloned().collect::<Vec<_>>(), f(n).unknown.keys().cloned().collect::<Vec<_>>());
        assert_eq!(f("render").io_params, vec![(0, true)]);
        assert_eq!(f("line").io_params, vec![(0, true)]);
        assert!(f("to_err").effects.contains_key("stderr") && !f("to_err").unsure.contains("stderr"), "{:?}", keys("to_err"));
        assert!(f("to_buf").effects.is_empty() && f("to_buf").unknown.is_empty(), "{:?}", keys("to_buf"));
        assert!(f("to_file").effects.contains_key("fs.write"), "{:?}", keys("to_file"));
        assert!(f("direct").effects.contains_key("fs.write"), "{:?}", keys("direct"));
        // A writer of its own caller's: nothing here.
        assert!(f("mine").effects.is_empty() && f("mine").unknown.is_empty(), "{:?}", keys("mine"));
    }

    #[test]
    fn a_writer_kept_in_a_struct_is_the_callers() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-iofield-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"
use std::io::Write;
pub trait Fmt { fn write_null<W: ?Sized + Write>(&mut self, w: &mut W) { w.write_all(b"null").ok(); } }
pub struct Compact;
impl Fmt for Compact {}
pub struct Ser<W, F> { writer: W, formatter: F }
impl<W: Write> Ser<W, Compact> { pub fn new(writer: W) -> Self { Ser::with_formatter(writer, Compact) } }
impl<W: Write, F: Fmt> Ser<W, F> {
    pub fn with_formatter(writer: W, formatter: F) -> Self { Ser { writer, formatter } }
    pub fn null(&mut self) { self.formatter.write_null(&mut self.writer); }
}
pub fn to_writer<W: Write>(writer: W) { let mut s = Ser::new(writer); s.null(); }
pub struct Wrap<W>(W);
impl<W: Write> Wrap<W> { pub fn put(&mut self) { write!(self.0, "x").ok(); } }
pub fn wrap<W: Write>(w: W) -> Wrap<W> { Wrap(w) }
pub struct Count { n: usize }
impl Count { pub fn new(n: usize) -> Self { Count { n } } }
pub fn save(f: std::fs::File) { to_writer(f); }
pub fn shown() { let e = std::io::stderr(); wrap(e); }
pub fn buf() { let v: Vec<u8> = Vec::new(); to_writer(v); }
"#,
        )
        .unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        analyze(&mut k, &BTreeMap::new(), None, &Extern::new());
        let f = |n: &str| &k.fns[&format!("crate::{n}")];
        let keys = |n: &str| (f(n).effects.keys().cloned().collect::<Vec<_>>(), f(n).unknown.keys().cloned().collect::<Vec<_>>());
        assert_eq!(f("Ser::with_formatter").io_params, vec![(0, true)]);
        assert_eq!(f("to_writer").io_params, vec![(0, true)]);
        assert_eq!(f("wrap").io_params, vec![(0, true)]);
        assert!(f("Count::new").io_params.is_empty());
        assert!(f("save").effects.contains_key("fs.write"), "{:?}", keys("save"));
        assert!(f("shown").effects.contains_key("stderr"), "{:?}", keys("shown"));
        assert!(f("buf").effects.is_empty() && f("buf").unknown.is_empty(), "{:?}", keys("buf"));
    }

    #[test]
    fn a_writer_handed_to_a_dependency_is_the_callers() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-ioext-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"
pub fn show(v: &u8) { let e = std::io::stderr(); dep::to_writer(e, v).ok(); }
pub fn keep(v: &u8) { let b: Vec<u8> = Vec::new(); dep::to_writer(b, v).ok(); }
pub fn pass<W: std::io::Write>(w: W, v: &u8) { dep::to_writer(w, v).ok(); }
"#,
        )
        .unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let mut ext = Extern::new();
        ext.insert("crate dep".into(), vec![]);
        ext.insert("dep::to_writer".into(), vec![]);
        ext.insert("io dep::to_writer".into(), vec![("write".into(), "0".into(), false)]);
        analyze(&mut k, &BTreeMap::new(), None, &ext);
        let f = |n: &str| &k.fns[&format!("crate::{n}")];
        assert!(f("show").effects.contains_key("stderr"), "{:?}", f("show").effects.keys().collect::<Vec<_>>());
        assert!(f("keep").effects.is_empty());
        assert_eq!(f("pass").io_params, vec![(0, true)]);
    }

    #[test]
    fn values_handed_to_a_dependency_may_be_called_back() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-callback-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"
pub struct De { pub x: u8 }
impl serde::Deserializer for De { fn deserialize_any(self) { std::fs::write("w", "").ok(); } }
pub struct Plain { pub x: u8 }
impl std::fmt::Display for Plain { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { std::fs::write("p", "").ok(); Ok(()) } }
pub fn get<T: serde::Deserialize>() -> T { let de = De { x: 1 }; T::deserialize(de) }
pub fn parse(s: &str) { let de = De { x: 1 }; serde::from_str(s, de); }
pub fn shows(s: &str) { let p = Plain { x: 1 }; serde::from_str(s, p); }
pub fn makes() -> De { De { x: 1 } }
"#,
        )
        .unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let mut ext = Extern::new();
        ext.insert("crate serde".into(), vec![]);
        analyze(&mut k, &BTreeMap::new(), None, &ext);
        let f = |n: &str| &k.fns[&format!("crate::{n}")];
        // `T::deserialize(de)` and `serde::from_str(s, de)` may run `De`'s `Deserializer`
        // methods: possible, not certain.
        for n in ["get", "parse"] {
            assert!(f(n).effects.contains_key("fs.write") && f(n).unsure.contains("fs.write"), "{n}: {:?}", f(n).effects.keys().collect::<Vec<_>>());
        }
        // `Display` is std's, and `makes` hands its `De` to no other crate.
        assert!(f("shows").effects.is_empty() && f("makes").effects.is_empty());
    }

    #[test]
    fn chains_say_conditions_name_links_and_stored_closures() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-chains-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"
pub struct Disk;
pub struct Net;
impl Disk { pub fn name(&self) -> String { std::fs::read_to_string("n").unwrap_or_default() } }
impl Net { pub fn name(&self) -> String { std::net::TcpStream::connect("h:1").ok(); String::new() } }
pub struct Tmp { path: Disk, n: u8 }
pub fn split(t: Tmp) { let Tmp { path, .. } = t; path.name(); }
pub fn arm(t: Tmp) { match t { Tmp { path, .. } => { path.name(); } } }
fn make<T>(_: T) -> T { todo!() }
pub struct One;
impl One { pub fn shut(&self) { std::fs::remove_file("x").ok(); } }
pub fn single(x: impl Sized) { let y = make(x); y.shut(); }
pub fn cond(d: &Disk, quiet: bool) {
    if !quiet { d.name(); }
    else { std::fs::write("a", "").ok(); }
}
pub fn same_line(d: &Disk, quiet: bool) { if !quiet { d.name(); } else { std::fs::read("a").ok(); } }
pub fn sized(f: &std::fs::File) { f.set_len(0).ok(); }
pub fn times(p: &std::path::Path) { let t = std::fs::FileTimes::new(); std::fs::metadata(p).map(|m| m.len()).ok(); drop(t); }
pub struct Hooks { done: Option<Box<dyn Fn()>> }
impl Hooks { pub fn finish(&mut self) { self.done = Some(Box::new(|| { std::fs::write("d", "").ok(); })); } }
"#,
        )
        .unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        analyze(&mut k, &BTreeMap::new(), None, &Default::default());
        let fx = |id: &str| -> Vec<String> {
            let f = &k.fns[&format!("crate::{id}")];
            f.effects.keys().map(|e| if f.unsure.contains(e) { format!("{e}?") } else { e.clone() }).collect()
        };
        let chain = |id: &str, e: &str| crate::check::witness(&k, &format!("crate::{id}"), e);
        // A field taken out with a struct pattern has the field's type.
        assert_eq!(fx("split"), ["fs.read"]);
        assert_eq!(fx("arm"), ["fs.read"]);
        // A method of a value of unknown type, linked by its name only: never certain.
        assert_eq!(fx("single"), ["fs.write?"]);
        assert!(chain("single", "fs.write").contains("linked by name only"), "{}", chain("single", "fs.write"));
        // The condition a call runs under.
        assert!(chain("cond", "fs.read").contains("(under `if !quiet`)"), "{}", chain("cond", "fs.read"));
        assert!(chain("cond", "fs.write").contains("(under `else of if !quiet`)"), "{}", chain("cond", "fs.write"));
        // A line with calls under different conditions names none.
        assert!(!chain("same_line", "fs.read").contains("(under"), "{}", chain("same_line", "fs.read"));
        // Writing to an open file; building `FileTimes` and reading `Metadata` touch nothing.
        assert_eq!(fx("sized"), ["fs.write"]);
        assert_eq!(fx("times"), ["fs.read"]);
        // A closure stored for later.
        assert!(chain("Hooks::finish", "fs.write").contains("a closure stored here"), "{}", chain("Hooks::finish", "fs.write"));
    }

    #[test]
    fn statics_fn_pointers_and_unknown_answers() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-unknown-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"u\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"use std::sync::LazyLock;
static PATHS: LazyLock<Vec<u8>> = LazyLock::new(|| std::process::Command::new("git").output().unwrap().stdout);
pub fn paths() -> usize { PATHS.len() }
lazy_static::lazy_static! { static ref HOME: String = std::env::var("HOME").unwrap(); }
pub fn home() -> usize { HOME.len() }
pub struct VTable { drop: fn() }
fn remove() { std::fs::remove_file("x").ok(); }
pub fn vtable() -> VTable { VTable { drop: remove } }
pub fn drop_it(v: &VTable) { (v.drop)() }
pub struct Hook { run: Box<dyn Fn()> }
pub fn fire(h: &Hook) { (h.run)() }
pub fn fire_twice(h: &Hook) { fire(h); fire(h); }
pub fn pure() -> u8 { 1 }
"#,
        )
        .unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        analyze(&mut k, &BTreeMap::new(), None, &Default::default());
        let f = |id: &str| &k.fns[&format!("crate::{id}")];
        // A static's initializer runs when the static is first used.
        assert!(f("paths").effects.contains_key("process"), "{:?}", f("paths").effects);
        assert!(f("home").effects.contains_key("env"), "{:?}", f("home").effects);
        // A function named as a field's value in a struct literal is what a call through the
        // field may run.
        assert!(f("drop_it").effects.contains_key("fs.write"));
        assert!(f("drop_it").unknown.is_empty(), "{:?}", f("drop_it").unknown);
        // A closure kept in a field that nothing visible puts there: neither yes nor no.
        for id in ["fire", "fire_twice"] {
            assert!(f(id).effects.is_empty());
            assert!(f(id).unknown.contains_key("process") && f(id).unknown.contains_key("fs.write"));
        }
        let ans = |id: &str, e: &str| crate::render::show(&k, &crate::spec::Spec { effect_rules: BTreeMap::new(), nodes: BTreeMap::new() }, &[], &format!("crate::{id}"), &crate::render::ShowOpts { effect: Some(e.into()), ..Default::default() }).unwrap();
        assert!(ans("fire_twice", "net").contains("unknown, `net` is neither proven nor ruled out"), "{}", ans("fire_twice", "net"));
        assert!(ans("fire_twice", "net").contains("src/lib.rs:11"), "{}", ans("fire_twice", "net"));
        assert!(ans("pure", "net").contains("no `net`"));
        assert!(ans("drop_it", "net").contains("no `net`"));
    }

    #[test]
    fn calls_through_function_pointers() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-fnptr-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"p\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"pub type Exec = fn(&str) -> u8;
pub enum Cmd { Builtin(Exec), Other }
fn rm(p: &str) -> u8 { std::fs::remove_file(p).ok(); 0 }
fn var(p: &str) -> u8 { std::env::var(p).ok(); 0 }
pub fn infer(name: &str) -> Cmd { match name { "rm" => Cmd::Builtin(rm), "var" => Cmd::Builtin(var), _ => Cmd::Other } }
pub fn exec(c: Cmd, a: &str) -> u8 { match c { Cmd::Builtin(f) => f(a), Cmd::Other => 0 } }
pub fn run(name: &str) -> u8 { exec(infer(name), name) }
fn version() -> Option<u8> { std::env::var("V").ok().map(|_| 1) }
pub fn shadow() -> u8 { let Some(version) = version() else { return 0 }; version }
pub fn given(f: &dyn Fn(&str) -> u8) -> u8 { f("x") }
"#,
        )
        .unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        analyze(&mut k, &BTreeMap::new(), None, &Default::default());
        let f = |id: &str| &k.fns[&format!("crate::{id}")];
        // Taking a function as a value runs nothing.
        assert!(f("infer").effects.is_empty(), "{:?}", f("infer").effects);
        assert!(f("infer").calls.iter().any(|(t, _, h)| t == "crate::rm" && *h == Hop::Value));
        // The call of the value from a variant declared `fn(&str) -> u8` (through the alias)
        // can run the functions of that type kept as values: possibly.
        assert!(f("exec").calls.iter().any(|(t, _, h)| t == "crate::rm" && *h == Hop::Ptr(2)), "{:?}", f("exec").calls);
        for id in ["exec", "run"] {
            assert!(f(id).effects.contains_key("fs.write") && f(id).unsure.contains("fs.write"), "{id}: {:?}", f(id).effects);
            assert!(f(id).effects.contains_key("env"));
        }
        // `let Some(version) = version()` calls the function `version`.
        assert!(f("shadow").effects.contains_key("env") && !f("shadow").unsure.contains("env"));
        // A closure the caller passes is not one of the functions kept as values.
        assert!(f("given").calls.iter().all(|(_, _, h)| !matches!(h, Hop::Ptr(_))));
    }

    #[test]
    fn paths_for_loops_and_the_best_chain() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-best-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"use std::path::Path;
pub struct Walk;
impl Iterator for Walk {
    type Item = u8;
    fn next(&mut self) -> Option<u8> { std::fs::read("x").ok(); None }
}
pub fn exists(p: &Path) -> bool { p.exists() }
pub fn walk(w: Walk) { for _ in w {} }
pub fn walk_unknown(xs: impl IntoIterator<Item = u8>) { for _ in xs {} }
pub fn both(p: &Path, flag: bool) {
    if flag { for _ in Walk {} }
    let _ = p.is_dir();
}
pub fn each(f: &dyn Fn(u8)) { f(1) }
"#,
        )
        .unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        analyze(&mut k, &BTreeMap::new(), None, &Default::default());
        let f = |id: &str| &k.fns[&format!("crate::{id}")];
        // `Path` methods that look at the file system read it.
        assert!(f("exists").effects.contains_key("fs.read") && !f("exists").unsure.contains("fs.read"));
        // A `for` loop calls `next` of what it walks.
        assert!(f("walk").effects.contains_key("fs.read"), "{:?}", f("walk").effects);
        assert!(f("walk_unknown").unknown.is_empty(), "{:?}", f("walk_unknown").unknown);
        let ans = |id: &str, e: &str| crate::render::show(&k, &crate::spec::Spec { effect_rules: BTreeMap::new(), nodes: BTreeMap::new() }, &[], &format!("crate::{id}"), &crate::render::ShowOpts { effect: Some(e.into()), ..Default::default() }).unwrap();
        // The chain shown is the one under no condition, not the first one found.
        let both = ans("both", "fs.read");
        let chain = both.split("Distinct places").next().unwrap();
        assert!(chain.contains("is_dir") && !chain.contains("Walk::next"), "{both}");
        assert!(both.contains("Distinct places where `fs.read` happens"), "{both}");
        // What a closure argument does belongs to the caller.
        assert!(ans("each", "net").contains("takes a closure or function as an argument"), "{}", ans("each", "net"));
        assert!(!ans("exists", "net").contains("takes a closure"));
    }
}
