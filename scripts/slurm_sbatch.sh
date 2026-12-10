#!/bin/bash
# first argument is git repo url, second is path to rclone config dir

#SBATCH --nodes=1
#SBATCH --gpus=1
#SBATCH --cpus-per-task=1

WORKDIR=${HOME}/git_slurm_ui/slurmdir_${SLURM_JOB_ID}
GIT_URL=$1
JOB_NAME=$2

TIME=$(date "+%m-%d-%Y_%H:%M")

mkdir -p "/mnt/jobdrive/${JOB_NAME}"

DRIVEDIR="/mnt/jobdrive/${JOB_NAME}

git clone "${GIT_URL}" "${WORKDIR}"

cd "${WORKDIR}"

chmod +x job.sh
./job.sh

echo "Job Success!"

cp "$WORKDIR" "${DRIVEDIR}/${TIME}/"
cp "${HOME}/git_slurm_ui/slurmout_${SLURM_JOB_ID}" "${DRIVEDIR}/${TIME}/"

cd /tmp
rm -rf "${WORKDIR}"
rm -rf "${HOME}/git_slurm_ui/slurmout_${SLURM_JOB_ID}"
