#!/usr/bin/env python3
"""
NanoCoin Pool Miner for Rig - 5x RTX 3080 Ti
Connects to pool and mines blocks
"""

import hashlib
import json
import time
import requests
from concurrent.futures import ThreadPoolExecutor
import subprocess

POOL_URL = "http://192.168.88.35:8081"
MINER_ID = "rig_5gpu_master"

def fetch_job():
    """Fetch mining job from pool"""
    try:
        response = requests.get(f"{POOL_URL}/job", timeout=5)
        if response.status_code == 200:
            return response.json()
    except Exception as e:
        print(f"❌ Error fetching job: {e}")
    return None

def submit_share(job_id, nonce, hash_hex):
    """Submit found share to pool"""
    try:
        data = {
            "job_id": job_id,
            "miner_id": MINER_ID,
            "nonce": nonce,
            "hash": hash_hex
        }
        response = requests.post(f"{POOL_URL}/submit", json=data, timeout=5)
        return response.json()
    except Exception as e:
        print(f"❌ Error submitting: {e}")
    return None

def mine_on_gpu(gpu_id, job, result_queue):
    """Mine on specific GPU"""
    print(f"⛏️  GPU {gpu_id}: Starting mining...")
    
    job_id = job["id"]
    prev_hash = job["previous_hash"]
    difficulty = job["difficulty"]
    target = "0" * difficulty
    
    nonce = gpu_id * 1000000  # Offset for each GPU
    
    while True:
        # Create block data
        data = f"{job_id}{prev_hash}{nonce}"
        hash_result = hashlib.sha256(data.encode()).hexdigest()
        
        # Check difficulty
        if hash_result.startswith(target):
            print(f"🎉 GPU {gpu_id}: Found valid nonce!")
            print(f"   Nonce: {nonce}")
            print(f"   Hash: {hash_result[:16]}...")
            
            result_queue.put({
                "gpu_id": gpu_id,
                "nonce": nonce,
                "hash": hash_result
            })
            return
        
        nonce += 5  # Skip for other GPUs
        
        if nonce % 100000 == 0:
            print(f"   GPU {gpu_id}: Tried {nonce} hashes...")

def main():
    print("🖤 NanoCoin Pool Miner v2.0")
    print("============================")
    print(f"Pool: {POOL_URL}")
    print(f"Miner: {MINER_ID}")
    print(f"GPUs: 5x RTX 3080 Ti")
    print()
    
    # Check GPUs
    try:
        result = subprocess.run(["nvidia-smi", "-L"], capture_output=True, text=True)
        gpus = result.stdout.strip().split('\n')
        print(f"🎮 Found {len(gpus)} GPUs:")
        for gpu in gpus:
            print(f"   {gpu}")
        print()
    except:
        print("⚠️  nvidia-smi not available")
    
    # Mining loop
    while True:
        # Fetch job
        print("⛏️  Fetching job from pool...")
        job = fetch_job()
        
        if not job:
            print("   Retrying in 5 seconds...")
            time.sleep(5)
            continue
        
        print(f"   Job: {job['id']} | Difficulty: {job['difficulty']}")
        print()
        
        # Mine on all 5 GPUs (simulated with threads for now)
        from queue import Queue
        result_queue = Queue()
        
        with ThreadPoolExecutor(max_workers=5) as executor:
            for gpu_id in range(5):
                executor.submit(mine_on_gpu, gpu_id, job, result_queue)
            
            # Wait for result
            result = result_queue.get()
            
            # Submit share
            print(f"\n📤 Submitting share from GPU {result['gpu_id']}...")
            response = submit_share(job["id"], result["nonce"], result["hash"])
            
            if response and response.get("accepted"):
                print(f"✅ Share accepted! Reward: {response.get('reward', 0)} NANO")
            else:
                print(f"❌ Share rejected")
        
        print()
        time.sleep(1)

if __name__ == "__main__":
    main()
