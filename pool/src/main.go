package main

import (
	"encoding/json"
	"fmt"
	"net/http"
	"sync"
	"time"

	"github.com/gin-gonic/gin"
	"github.com/sirupsen/logrus"
)

var log = logrus.New()

// Job represents mining work
type Job struct {
	ID            string `json:"id"`
	BlockHeight   uint64 `json:"block_height"`
	PreviousHash  string `json:"previous_hash"`
	Difficulty    uint32 `json:"difficulty"`
	Timestamp     int64  `json:"timestamp"`
	TargetAddress string `json:"target_address"`
}

// Share represents submitted work
type Share struct {
	JobID       string `json:"job_id"`
	MinerID     string `json:"miner_id"`
	Nonce       uint64 `json:"nonce"`
	Hash        string `json:"hash"`
	Timestamp   int64  `json:"timestamp"`
	Accepted    bool   `json:"accepted"`
	Reward      float64 `json:"reward"`
}

// Pool state
type Pool struct {
	mu         sync.RWMutex
	currentJob *Job
	shares     []Share
	miners     map[string]*Miner
	totalHash  uint64
	blocksFound uint64
}

// Miner represents connected worker
type Miner struct {
	ID         string  `json:"id"`
	HashRate   float64 `json:"hash_rate"`
	Shares     uint64  `json:"shares"`
	LastSeen   int64   `json:"last_seen"`
	TotalReward float64 `json:"total_reward"`
}

func NewPool() *Pool {
	return &Pool{
		miners: make(map[string]*Miner),
		shares: make([]Share, 0),
	}
}

// Generate new mining job
func (p *Pool) generateJob() *Job {
	p.mu.Lock()
	defer p.mu.Unlock()
	
	job := &Job{
		ID:            fmt.Sprintf("job_%d", time.Now().UnixNano()),
		BlockHeight:   p.blocksFound + 1,
		PreviousHash:  "0000000000000000", // Would come from blockchain
		Difficulty:    6,
		Timestamp:     time.Now().Unix(),
		TargetAddress: "nano_pool_address",
	}
	
	p.currentJob = job
	return job
}

// Submit share from miner
func (p *Pool) submitShare(share Share) (bool, float64) {
	p.mu.Lock()
	defer p.mu.Unlock()
	
	// Validate hash (simplified)
	if len(share.Hash) > 6 && share.Hash[:6] == "000000" {
		share.Accepted = true
		share.Reward = 50.0 // Block reward
		p.blocksFound++
		
		// Update miner stats
		if miner, ok := p.miners[share.MinerID]; ok {
			miner.Shares++
			miner.TotalReward += share.Reward
		}
		
		p.shares = append(p.shares, share)
		return true, share.Reward
	}
	
	return false, 0
}

var pool = NewPool()

func main() {
	log.Info("🖤 NanoCoin Mining Pool v2.0")
	log.Info("=============================")
	
	gin.SetMode(gin.ReleaseMode)
	r := gin.New()
	r.Use(gin.Recovery())
	
	// Job endpoint - miners get work here
	r.GET("/job", func(c *gin.Context) {
		job := pool.generateJob()
		c.JSON(http.StatusOK, job)
	})
	
	// Submit endpoint - miners submit shares
	r.POST("/submit", func(c *gin.Context) {
		var share Share
		if err := c.BindJSON(&share); err != nil {
			c.JSON(http.StatusBadRequest, gin.H{"error": "Invalid share"})
			return
		}
		
		accepted, reward := pool.submitShare(share)
		c.JSON(http.StatusOK, gin.H{
			"accepted": accepted,
			"reward":   reward,
		})
	})
	
	// Stats endpoint
	r.GET("/stats", func(c *gin.Context) {
		pool.mu.RLock()
		defer pool.mu.RUnlock()
		
		c.JSON(http.StatusOK, gin.H{
			"blocks_found": pool.blocksFound,
			"active_miners": len(pool.miners),
			"current_difficulty": 6,
			"total_shares": len(pool.shares),
		})
	})
	
	// Health check
	r.GET("/health", func(c *gin.Context) {
		c.JSON(http.StatusOK, gin.H{"status": "healthy"})
	})
	
	// Generate first job
	pool.generateJob()
	
	log.Info("⛏️  Pool started on :8081")
	log.Info("   Endpoints:")
	log.Info("   - GET  /job      - Get mining work")
	log.Info("   - POST /submit   - Submit share")
	log.Info("   - GET  /stats    - Pool statistics")
	log.Info("   - GET  /health   - Health check")
	
	if err := r.Run(":8081"); err != nil {
		log.Fatal(err)
	}
}
