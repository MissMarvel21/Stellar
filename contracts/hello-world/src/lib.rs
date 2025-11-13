#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, Symbol, String, symbol_short};

// Job structure to store freelance service details
#[contracttype]
#[derive(Clone)]
pub struct Job {
    pub job_id: u64,
    pub client: Address,
    pub freelancer: Address,
    pub description: String,
    pub amount: i128,
    pub is_completed: bool,
    pub is_paid: bool,
}

// Counter for generating unique job IDs
const JOB_COUNT: Symbol = symbol_short!("JOB_CNT");

// Mapping job ID to Job struct
#[contracttype]
pub enum JobBook {
    Job(u64),
}

#[contract]
pub struct FreelanceMarketplace;

#[contractimpl]
impl FreelanceMarketplace {
    
    // Function to create a new job with escrow payment
    pub fn create_job(
        env: Env,
        client: Address,
        freelancer: Address,
        description: String,
        amount: i128,
    ) -> u64 {
        // Verify client identity
        client.require_auth();
        
        // Get and increment job counter
        let mut job_count: u64 = env.storage().instance().get(&JOB_COUNT).unwrap_or(0);
        job_count += 1;
        
        // Create new job instance
        let new_job = Job {
            job_id: job_count,
            client: client.clone(),
            freelancer: freelancer.clone(),
            description,
            amount,
            is_completed: false,
            is_paid: false,
        };
        
        // Store job data
        env.storage().instance().set(&JobBook::Job(job_count), &new_job);
        env.storage().instance().set(&JOB_COUNT, &job_count);
        
        // Extend TTL for storage
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Job created with ID: {}", job_count);
        
        job_count
    }
    
    // Function for freelancer to mark job as completed
    pub fn complete_job(env: Env, job_id: u64, freelancer: Address) {
        // Verify freelancer identity
        freelancer.require_auth();
        
        // Get job details
        let mut job = Self::view_job(env.clone(), job_id);
        
        // Verify the caller is the assigned freelancer
        if job.freelancer != freelancer {
            log!(&env, "Unauthorized: Only assigned freelancer can complete job");
            panic!("Unauthorized freelancer");
        }
        
        // Verify job exists and is not already completed
        if job.job_id == 0 || job.is_completed {
            log!(&env, "Job not found or already completed");
            panic!("Invalid job status");
        }
        
        // Mark job as completed
        job.is_completed = true;
        
        // Update job data
        env.storage().instance().set(&JobBook::Job(job_id), &job);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Job ID: {} marked as completed", job_id);
    }
    
    // Function for client to release payment from escrow
    pub fn release_payment(env: Env, job_id: u64, client: Address) {
        // Verify client identity
        client.require_auth();
        
        // Get job details
        let mut job = Self::view_job(env.clone(), job_id);
        
        // Verify the caller is the client who created the job
        if job.client != client {
            log!(&env, "Unauthorized: Only client can release payment");
            panic!("Unauthorized client");
        }
        
        // Verify job is completed and not already paid
        if !job.is_completed || job.is_paid {
            log!(&env, "Job must be completed and not already paid");
            panic!("Invalid payment conditions");
        }
        
        // Mark job as paid
        job.is_paid = true;
        
        // Update job data
        env.storage().instance().set(&JobBook::Job(job_id), &job);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Payment released for Job ID: {}", job_id);
    }
    
    // Function to view job details by job ID
    pub fn view_job(env: Env, job_id: u64) -> Job {
        let key = JobBook::Job(job_id);
        
        env.storage().instance().get(&key).unwrap_or(Job {
            job_id: 0,
            client: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            freelancer: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            description: String::from_str(&env, "Not_Found"),
            amount: 0,
            is_completed: false,
            is_paid: false,
        })
    }
}

mod test;