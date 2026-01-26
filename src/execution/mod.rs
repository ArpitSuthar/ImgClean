pub mod backup;
pub mod delete;

use anyhow::Result;
use std::path::Path;
use crate::models::action_plan::ActionPlan;
use self::backup::BackupService;
use self::delete::DeletionService;

pub struct ExecutionPipeline;

impl ExecutionPipeline {
    pub fn execute(plan: &ActionPlan, backup_root: &Path) -> Result<usize> {
        if !plan.user_approved {
            anyhow::bail!("Plan not approved by user.");
        }
        
        let backup_svc = BackupService::new(backup_root)?;
        let mut deleted_count = 0;
        
        for target in &plan.deletion_targets {
            println!("Deleting: {:?}", target.path);
            
            // Backup
            // Note: BackupService.backup return path, we could log it
            let _backup_path = backup_svc.backup(&target.path, &plan.session_id)?;
            
            // Delete with verification
            DeletionService::delete(&target.path, &target.content_hash)?;
            
            deleted_count += 1;
        }
        
        Ok(deleted_count)
    }
}
