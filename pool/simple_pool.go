package main

import (
	"encoding/json"
	"fmt"
	"net/http"
	"sync"
	"time"
)

// Job represents mining work
type Job struct {
	ID           string `json:"id"`
	BlockHeight  uint64 `json:"block_height"`
	PreviousHash string `json:"previous_hash"`
	Difficulty   uint32 `json:"difficulty"`
}

// Share represents submitted work
type Share struct {
	JobID   string `json:"job_id"`
	MinerID string `json:"miner_id"`
	Nonce   uint64 `json:"nonce"`
	Hash    string `json:"hash"`
}

var (
	mu          sync.RWMutex
	currentJob  Job
	blocksFound uint64
	miners      = make(map[string]uint64)
)

func generateJob() Job {
	mu.Lock()
	defer mu.Unlock()
	
	currentJob = Job{
		ID:           fmt.Sprintf("job_%d", time.Now().Unix()),
		BlockHeight:  blocksFound + 1,
		PreviousHash: "0000000000000000",
		Difficulty:   6,
	}
	return currentJob
}

func jobHandler(w http.ResponseWriter, r *http.Request) {
	job := generateJob()
	json.NewEncoder(w).Encode(job)
}

func submitHandler(w http.ResponseWriter, r *http.Request) {
	var share Share
	json.NewDecoder(r.Body).Decode(&share)
	
	mu.Lock()
	defer mu.Unlock()
	
	// Simplified validation
	if len(share.Hash) > 6 && share.Hash[:6] == "000000" {
		blocksFound++
		miners[share.MinerID]++
		
		w.Header().Set("Content-Type", "application/json")
		json.NewEncoder(w).Encode(map[string]interface{}{
			"accepted": true,
			"reward":   50.0,
		})
		return
	}
	
	json.NewEncoder(w).Encode(map[string]interface{}{
		"accepted": false,
	})
}

func statsHandler(w http.ResponseWriter, r *http.Request) {
	mu.RLock()
	defer mu.RUnlock()
	
	json.NewEncoder(w).Encode(map[string]interface{}{
		"blocks_found":   blocksFound,
		"active_miners": len(miners),
		"difficulty":     6,
	})
}

func main() {
	fmt.Println("🖤 NanoCoin Pool v2.0 (Simple)")
	fmt.Println("================================")
	fmt.Println()
	
	http.HandleFunc("/job", jobHandler)
	http.HandleFunc("/submit", submitHandler)
	http.HandleFunc("/stats", statsHandler)
	
	generateJob()
	
	fmt.Println("⛏️  Pool started on :8081")
	fmt.Println("   GET  /job    - Get work")
	fmt.Println("   POST /submit - Submit share")
	fmt.Println("   GET  /stats  - Statistics")
	
	http.ListenAndServe(":8081", nil)
}
