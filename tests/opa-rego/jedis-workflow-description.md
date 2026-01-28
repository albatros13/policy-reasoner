# Workflow Description: "Test Jedis"

This workflow represents a **Star Wars-themed test scenario** that simulates a two-step process involving Jedi operations across different planets.

## Overview

The workflow is identified as **"test-jedis"** and is initiated by the user **"Darth Sidious"** (ironically, the Sith Lord is orchestrating Jedi activities).

## Workflow Steps

### Step 1: Lightsaber Customization
- **Task**: `color-obi-wan-lightsaber`
- **Location**: Tatooine (the desert planet)
- **Operation**: Takes a "jedis" dataset as input and produces a modified "jedis" dataset as output
- **Purpose**: Appears to simulate customizing Obi-Wan Kenobi's lightsaber color

### Step 2: Jedi Promotion
- **Task**: `promote-anakin-to-master`
- **Location**: Moraband (the ancient Sith homeworld)
- **Operation**: Takes the modified "jedis" dataset from Step 1 and produces a final "jedis" dataset
- **Purpose**: Simulates promoting Anakin Skywalker to Jedi Master rank
- **Completion**: The workflow ends after this step

## Technical Structure

- **Execution Flow**: Sequential (Step 1 → Step 2 → Stop)
- **Data Flow**: The "jedis" dataset flows through both steps, being modified at each stage
- **Metadata**: No additional metadata is attached to any steps
- **Security**: No digital signature is present (`signature: null`)

## Workflow Diagram

<img src="jedis-workflow.png" alt="Jedis
workflow" width="200"/>