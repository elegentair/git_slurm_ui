use std::os::unix::fs::PermissionsExt;
use std::process::{Command, exit, id};
use std::{env, fs, io};
fn main() {
    // intro
    let borderchar = "------------------------------------------------------";
    println!("SLURM Job Submission");
    println!("{borderchar}");
    println!("hello");
    // get git url for repo to be cloned
    println!(
        "Please enter the url of the git repository to be used (ex: https://github.com/my_account/repo_name.git"
    );
    let mut git_url = String::new();
    io::stdin()
        .read_line(&mut git_url)
        .expect("Could not read from stdin!");

    let git_url = git_url.trim();

    // rclone configuration:

    // get home dir
    let home = env::var("HOME").unwrap_or_else(|e| {
        eprintln!("Error: Could not capture home environment variable! Full Error: {e}");
        exit(1);
    });

    // get pid
    let id = id();
    // Checks for file on mounted drive to see if mounted properly
    let drive_exists = fs::exists("/mnt/jobdrive/exists");
    match drive_exists {
        Ok(true) => println!("Drive exists and is correctly mounted at '/mnt/jobdrive'!"),
        Ok(false) => println!("Drive is not mounted at '/mnt/jobdrive', or 'exists' file has not been created on drive!"),
        Err(e) => {
            eprintln!("Error, filesystem could not be read! Full error: {e}");
            exit(1);
        }
    }
    
    // Ask if project has been approved
    println!("Has this job been approved by faculty to run on the computer?");
    println!("'Y' for Yes and 'N' for No");
    let mut approved = String::new();
    io::stdin()
        .read_line(&mut approved)
        .expect("IO Error: Failed to read input from terminal!");
    let approved = approved.trim();

    // check if it is empty
    if approved.is_empty() {
        eprintln!(
            "Error: No approval response provided! Please obtain approval from faculty if not already approved and try again!");
        exit(1);
    }

    // if not approved, remove configuration file and exit
    if approved != "Y" && approved != "y" {
        eprintln!(
            "Error! Job needs to be manually reviewed and approved before being submitted! Get approval from facutly and submit again!"
        );
        exit(1);
    }

    // Ask for the job name
    println!("What should the job name be?");
    let mut job_name = String::new();
    io::stdin()
        .read_line(&mut job_name)
        .expect("IO Error: Failed to read input from terminal!");
    let job_name = job_name.trim();

    if job_name.is_empty() {
        eprintln!("Error: No job name provided!");
        exit(1);
    }

    // submit slurm job
    let slurm_outfi = format!("{home}/git_slurm_ui/slurmout_%j/slurm_out");

    let sbat = Command::new("sbatch")
        .args(["--job-name", &job_name, "--output", &slurm_outfi])
        .arg("slurm_sbatch.sh")
        .arg(&git_url)
        .arg(&job_name)
        .status()
        .unwrap_or_else(|e| {
            eprintln!("Error: Could not issue sbatch command! Is it installed? Full error: {e}");
            exit(1);
        });

    if !sbat.success() {
        eprintln!("Error with sbatch command! git_slurm_ui terminatng! See above error messages!");
        exit(1);
    }
}

