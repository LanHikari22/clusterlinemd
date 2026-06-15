#![allow(dead_code)]

use std::{collections::HashMap, convert::{TryFrom, TryInto}, path::PathBuf, str::FromStr};

use crate::{errors::{ClusterlinePageRecordParseError, IndexedNameParseError}, silverbullet_plug_api::space};

/// For folders and files which start with an index, typically a triplet 000 to 999 unless 999 is exceeded.
#[derive(Debug)]
pub struct IndexedName {
    pub index: usize,
    pub name: String,
    /// The name parsed, including the index and title
    pub full: String,
}

impl FromStr for IndexedName {
    type Err = IndexedNameParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // The index may not necessarily come before a space
        let s1 = s
            .replace("-", " ")
            .replace("_", " ");

        let index_s = s1
            .split(" ")
            .next()
            .ok_or(IndexedNameParseError::InvalidIndexedNameFormat)?;

        let index = index_s
            .parse::<usize>()
            .map_err(IndexedNameParseError::InvalidIndexedNameIndex)?;

        let name = (&s[index_s.len()..]).trim().to_owned();

        Ok(Self {
            index,
            name,
            full: s.to_owned(),
        })
    }
}

#[derive(Debug)]
pub enum ProjectsLoc {
    Year(usize),
    Archive{archive_name: String},
}

#[derive(Debug)]
pub enum ProjectFolderName {
    Main,
    Proj{ty: String, folder: IndexedName},
    TopicProj{ty: String, folder: IndexedName},
    StatusProj{st: String, ty: String, folder: IndexedName},
    TopicStatusProj{st: String, ty: String, folder: IndexedName},
}

#[derive(Debug)]
pub enum NoteInfo {
    Subnote{ty: String, name: IndexedName},
    Mainnote,
}

#[derive(Debug)]
pub enum ClusterFolderName {
    Cluster{ty: String, folder: IndexedName},
    StatusCluster{st: String, ty: String, folder: IndexedName},
}

/// Folder structure is {user}/
///                     [archived/{archivename}
///                     |{yyyy}]/
///                     [{proj_ty}/{proj}
///                     |{proj_ty}/st/{proj_status}/{proj}
///                     |topic/{proj_ty}/{proj}
///                     |topic/{proj_ty}/st/{proj_status}/{proj}
///                     |main]/
///                     [st/{cluster_status}/{cluster_ty}/{cluster}/
///                     |{cluster_ty}/{cluster}]/
///                     [{subnote_ty}/{subnote}
///                     |{cluster}]
#[derive(Debug)]
pub struct ClusterlinePageRecord {
    pub user: String,
    pub proj_loc: ProjectsLoc,
    pub proj: ProjectFolderName,
    pub cluster: ClusterFolderName,
    pub note: NoteInfo,
    pub path: PathBuf,
}

impl ClusterlinePageRecord {
    pub fn cluster_name(&self) -> String {
        match &self.cluster {
            ClusterFolderName::Cluster { folder, .. } => folder.full.clone(),
            ClusterFolderName::StatusCluster { folder, .. } => folder.full.clone(),
        }
    }
}

impl TryFrom<PathBuf> for ClusterlinePageRecord {
    type Error = ClusterlinePageRecordParseError;
    
    fn try_from(value: PathBuf) -> Result<Self, Self::Error> {
        let levels = {
            let mut mut_levels = value
                .ancestors()
                .map(|path| path.file_name())
                .flatten()
                .map(|s| s.to_str())
                .flatten()
                .collect::<Vec<_>>();

            mut_levels.reverse();

            mut_levels
        };

        // At minimum, we have 6 layers for a valid path:
        // {user}/{yyyy}/main/{cluster_ty}/{cluster}/{cluster}.md
        if levels.len() < 6 {
            return Err(ClusterlinePageRecordParseError::ClusterlineInvalidPathFormat { _line: line!(), reason: "wrong min len"})
        }

        const MIN_IDX_USER: usize = 0;
        const MIN_IDX_LOC: usize = 1;
        const MIN_IDX_PROJ: usize = 2;
        const MIN_IDX_CLUSTER: usize = 3;
        const MIN_IDX_NOTE: usize = 5;

        let user = levels[MIN_IDX_USER].to_owned();

        // adv_xxx are in accordance with how much more than the minimum expected length of branches.
        // eg the minimum for [A/B|X/Y/Z|P/Q] is 2, so the advance would be 0, 1, 0.

        // [archived/{archivename}|{yyyy}]/
        let (adv_archive, proj_loc) = {
            if levels[MIN_IDX_LOC] == "archived" {
                Ok((1, ProjectsLoc::Archive { archive_name: levels[2].to_owned() }))
            } else {
                let year = levels[1].parse::<usize>()
                    .map_err(ClusterlinePageRecordParseError::InvalidYear)?;

                if year < 1000 || year > 9999 {
                    Err(ClusterlinePageRecordParseError::InvalidYearRange)
                } else {
                    Ok((0, ProjectsLoc::Year(year)))
                }
            }
        }?;

        // [{proj_ty}/{proj}|{proj_ty}/st/{proj_status}/{proj}|
        //  topic/{proj_ty}/{proj}|topic/{proj_ty}/st/{proj_status}/{proj}|main]/
        let (adv_proj, proj) = {
            if levels[MIN_IDX_PROJ + 0 + adv_archive] == "main" {
                // main
                Ok((0, ProjectFolderName::Main))
            } else if levels[MIN_IDX_PROJ + 1 + adv_archive] == "st" {
                // {proj_ty}/st/{proj_status}/{proj}
                if MIN_IDX_PROJ + 3 + adv_archive >= levels.len() {
                    Err(ClusterlinePageRecordParseError::ClusterlineInvalidPathFormat { _line: line!(), reason: "not enough levels" })
                } else {
                    Ok((3, ProjectFolderName::StatusProj { 
                        st: levels[MIN_IDX_PROJ + 2 + adv_archive].to_owned(), 
                        ty: levels[MIN_IDX_PROJ + 0 + adv_archive].to_owned(), 
                        folder: levels[MIN_IDX_PROJ + 3 + adv_archive].parse::<IndexedName>()?,
                    }))
                }
            } else if levels[MIN_IDX_PROJ + 0 + adv_archive] == "topic" {
                if levels[MIN_IDX_PROJ + 2 + adv_archive] == "st" {
                    // topic/{proj_ty}/st/{proj_status}/{proj}
                    if MIN_IDX_PROJ + 4 + adv_archive >= levels.len() {
                        Err(ClusterlinePageRecordParseError::ClusterlineInvalidPathFormat{ _line: line!(), reason: "not enough levels"})
                    } else {
                        Ok((4, ProjectFolderName::TopicStatusProj {
                            st: levels[MIN_IDX_PROJ + 3 + adv_archive].to_owned(),
                            ty: levels[MIN_IDX_PROJ + 1 + adv_archive].to_owned(),
                            folder: levels[MIN_IDX_PROJ + 4 + adv_archive].parse::<IndexedName>()?,
                        }))
                    }
                } else {
                    // topic/{proj_ty}/{proj}
                    if MIN_IDX_PROJ + 2 + adv_archive >= levels.len() {
                        Err(ClusterlinePageRecordParseError::ClusterlineInvalidPathFormat{ _line: line!(), reason: "not enough levels"})
                    } else {
                        Ok((2, ProjectFolderName::TopicProj {
                            ty: levels[MIN_IDX_PROJ + 1 + adv_archive].to_owned(),
                            folder: levels[MIN_IDX_PROJ + 2 + adv_archive].parse::<IndexedName>()?,
                        }))
                    }
                }
            } else {
                // {proj_ty}/{proj}
                Ok((1, ProjectFolderName::Proj { 
                    ty: levels[MIN_IDX_PROJ + 0 + adv_archive].to_owned(), 
                    folder: levels[MIN_IDX_PROJ + 1 + adv_archive].parse::<IndexedName>()?, 
                }))
            }
        }?;

        // [st/{cluster_status}/{cluster_ty}/{cluster}/|{cluster_ty}/{cluster}]/
        let (adv_cluster, cluster) = {
            if levels[3 + adv_archive + adv_proj] == "st" {
                // st/{cluster_status}/{cluster_ty}/{cluster}/
                if MIN_IDX_CLUSTER + 3 + adv_archive + adv_proj >= levels.len() {
                    Err(ClusterlinePageRecordParseError::ClusterlineInvalidPathFormat{ _line: line!(), reason: "not enough levels" })
                } else {
                    Ok((2, ClusterFolderName::StatusCluster {
                        st: levels[MIN_IDX_CLUSTER + 1 + adv_archive + adv_proj].to_owned(),
                        ty: levels[MIN_IDX_CLUSTER + 2 + adv_archive + adv_proj].to_owned(),
                        folder: levels[MIN_IDX_CLUSTER + 3 + adv_archive + adv_proj].parse::<IndexedName>()?,
                    }))
                }
            } else {
                // {cluster_ty}/{cluster}
                if MIN_IDX_CLUSTER + 1 + adv_archive + adv_proj >= levels.len() {
                    Err(ClusterlinePageRecordParseError::ClusterlineInvalidPathFormat{ _line: line!(), reason: "not enough levels" })
                } else {
                    Ok((0, ClusterFolderName::Cluster {
                        ty: levels[MIN_IDX_CLUSTER + 0 + adv_archive + adv_proj].to_owned(),
                        folder: levels[MIN_IDX_CLUSTER + 1 + adv_archive + adv_proj].parse::<IndexedName>()?,
                    }))
                }
            }
        }?;

        let cluster_name = {
            match &cluster {
                ClusterFolderName::Cluster { folder, .. } => folder,
                ClusterFolderName::StatusCluster { folder, .. } => folder,
            }
        };

        // [{subnote_ty}/{subnote}|{cluster}]
        let note = {
            if MIN_IDX_NOTE + adv_archive + adv_proj + adv_cluster == levels.len() - 1 {
                // Just one more level; this must be a mainnote.
                // crate::util::logging::console_log(&format!("main? (len {}) (levels {levels:?}) (c {})", levels.len(), cluster_name.full));

                if levels[MIN_IDX_NOTE + adv_archive + adv_proj + adv_cluster] != cluster_name.full {
                    Err(ClusterlinePageRecordParseError::MainNoteNameNotClusterName)
                } else {
                    Ok(NoteInfo::Mainnote)
                }
            } else if MIN_IDX_NOTE + adv_archive + adv_proj + adv_cluster == levels.len() - 2 {
                let subnote_ty = levels[MIN_IDX_NOTE + 0 + adv_archive + adv_proj + adv_cluster].to_owned();
                let subnote = levels[MIN_IDX_NOTE + 1 + adv_archive + adv_proj + adv_cluster].parse::<IndexedName>()?;

                Ok(NoteInfo::Subnote { ty: subnote_ty, name: subnote })
            } else {
                // Too many levels.
                Err(ClusterlinePageRecordParseError::ClusterlineInvalidPathFormat { _line: line!(), reason: "too many levels" })
            }
        }?;

        Ok(ClusterlinePageRecord {
            user,
            proj_loc,
            proj,
            cluster,
            note,
            path: value,
        })
    }
}

/// Returns all note records and any paths that are in a malformed cluster
pub async fn index_space_for_clusters() -> (Vec<ClusterlinePageRecord>, Vec<PathBuf>) {
    let page_names = space::list_pages().await
        .into_iter()
        .map(|pm| pm.name)
        .collect::<Vec<_>>();

    let records = page_names
        .iter()
        .map(|s| PathBuf::from_str(s))
        .flatten() // infallible
        .map(|p| {
            // crate::util::logging::console_log(&format!("Proessing {p:?}"));

            p
        })
        .map(TryInto::<ClusterlinePageRecord>::try_into)
        .map(|x| {
            // if let Err(e) = &x {
            //     crate::util::logging::console_log(&format!("error: {e:?}"));
            // }

            x
        })
        .flatten() // only give me what passes as a clusterline page record
        .collect::<Vec<_>>();

    // We need to validate the clusters here. Valid clusters must have a main note.
    let clusters_in_use = records
        .iter()
        .filter(|rec| matches!(rec.note, NoteInfo::Mainnote))
        .map(|rec| (rec.cluster_name(), ()))
        .collect::<HashMap<String, ()>>();

    let mut mut_in_invalid_cluster = vec![];

    
    // crate::util::logging::console_log(&format!("all keys: {clusters_in_use:?}"));

    let filtered_records = records
        .into_iter()
        .filter(|rec| {
            match &rec.note {
                NoteInfo::Subnote { .. } => {
                    // Make sure there is a main note for this
                    let valid = clusters_in_use.contains_key(&rec.cluster_name());

                    // crate::util::logging::console_log(&format!("valid? (v {valid}) (cn {}) (p {:?})", rec.cluster_name(), rec.path));

                    if !valid {
                        mut_in_invalid_cluster.push(rec.path.clone());
                    }

                    valid
                },
                NoteInfo::Mainnote => true,
            }
        })
        .collect::<Vec<_>>();

    (filtered_records, mut_in_invalid_cluster)
}
