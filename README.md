# Blockchain-based federated learning


---

[TOC]

---

# About this project

This project aims to allow one to take advantage of the blockchain SecretNetwork to perform the aggregation of models during a federated learning while conserving the privacy of the parameters.

This repo contains the source code of the smart contract and a Python library to interact with the contract.


# Prerequisite

## Compilation

```bash
sudo apt-get install git make

curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup target add wasm32-unknown-unknown
```

## Test environment (optional)

It is possible to test this contract on a locally hosted SecretNetwork called LocalSecret.

To do so, Docker is required. Then to start the network :

`docker run -it -p 9091:9091 -p 26657:26657 -p 1317:1317 -p 5000:5000 --name localsecret ghcr.io/scrtlabs/localsecret:latest`

## SecretCLI

SecretCLI is a client to interact with a Network

### Installation

```bash
wget https://github.com/scrtlabs/SecretNetwork/releases/latest/download/secretcli-Linux
chmod +x secretcli-Linux
sudo mv secretcli-Linux /usr/local/bin/secretcli
```

### Configuration

Here are the 3 possible configurations depending on the network you want to use.

<details>
  <summary>LocalSecret</summary>
    <pre><code>
    secretcli config node http://localhost:26657
    secretcli config chain-id secretdev-1
    secretcli config keyring-backend test
    secretcli config output json
    </code></pre>
</details>
<details>
  <summary>TestNet</summary>
    <pre><code>
    secretcli config node https://rpc.pulsar.scrttestnet.com/
    secretcli config chain-id pulsar-3
    secretcli config keyring-backend test
    secretcli config output json
    </code></pre>
</details>
<details>
  <summary>SecretNetwork</summary>
    <pre><code>
    secretcli config node https://scrt.public-rpc.com
    secretcli config chain-id secret-4
    secretcli config keyring-backend test
    secretcli config output json
    </code></pre>
</details>

### Wallet management

To create a new wallet, you can let SecretCLI generate one for you or recover one if you have the mnemonic.
```bash
secretcli keys add <WALLET_LABEL>
secretcli keys add <WALLET_LABEL> --recover
```

To get tokens, you can use these faucets:
- TestNet: [https://faucet.pulsar.scrttestnet.com/](https://faucet.pulsar.scrttestnet.com/)
- LocalSecret: `curl http://localhost:5000/faucet?address=<WALLET_SECRET>`

On LocalSecret, you can also use the 4 provided wallets by default.

More information about [SecretCLI](https://docs.scrt.network/secret-network-documentation/infrastructure/secret-cli).

## Python requirements

`pip install secret-sdk`


# Installation

## Compilation

These steps will clone the repo, compile the contract and compress it.

```bash
git clone git@gitlab.eurecom.fr:dontenvi/blockchain-based-federated-learning.git
cd blockchain-based-federated-learning
make build
```

## Uploading on the network

Once the contract has been compiled, you can upload it on the network with the following command (replace the values accordingly to your configuration as seen on the SecretCLI section):

```bash
secretcli tx compute store contract.wasm.gz --gas 5000000 --from <WALLET_LABEL> --chain-id <CHAIN_ID> -y
```

You can check that the contract has been uploaded and get his code ID and hash with
`secretcli query compute list-code`

Then you can instantiate a contract, either with the Python library or with SecretCLI: 

```bash
secretcli tx compute instantiate <CODE_ID> '{"threshold": <INTEGER>, "reference_vector": <VECTOR>, "aggregation": <INTEGER>, "trim_k": <INTEGER>, "users": <USER LIST>, "vector_size": <INTEGER>, "buffer_size": <INTEGER>, "nb_malicious": <INTEGER>}' --from <WALLET_LABEL> --label contract -y
```

For instance, using the krum techniques with 4 users for 10-parameters vectors:
```bash
secretcli tx compute instantiate <CODE_ID> '{"threshold": 0, "reference_vector": [], "aggregation": 4, "trim_k": 0, "users": ["secret1ap26qrlp8mcq2pg6r47w43l0y8zkqm8a450s03", "secret1fc3fzy78ttp0lwuujw7e52rhspxn8uj52zfyne", "secret1ajz54hz8azwuy34qwy9fkjnfcrvf0dzswy0lqq", "secret1ldjxljw7v4vk6zhyduywh04hpj0jdwxsmrlatf"], "vector_size": 10, "buffer_size": 4, "nb_malicious": 0}' --from <WALLET_LABEL> --label contract -y
```

You can check the instantiation and get the address of the contract with `secretcli query compute list-contract-by-code <CODE_ID>`


# How to use the contract

To interact with the contract, you can use the wrapper [ContractClient](python/ContractClient.py).

You can find an exemple on how to send vectors here [contract_tester](python/contract_tester.py).


## Contract explanation

### Instantiation

| Parameter        | Type          | Explanation                                      |
|------------------|---------------|--------------------------------------------------|
| threshold        | i32           | Threshold used by some techniques                |
| reference_vector | Vec\<i32\>    | Reference vector used for some techniques        |
| aggregation      | i32           | Aggregation technique, specified below           |
| trim_k           | i32           | Both number of highest and lowest trimmed values                                                  |
| users            | Vec\<String\> | List of the users' public addresses              |
| vector_size      | i64           | Size of the vectors, i.e. number of parameters   |
| buffer_size      | i64           | Number of vectors required before an aggregation |
| nb_malicious     | i32           | Number of possible malicious clients in the network                                                 |


**Aggregation techniques:**

| ID | Name                    |
|----|-------------------------|
| 1  | Norm Bounding L2        |
| 2  | Cosine Similarity       |
| 3  | Hamming Distance        |
| 4  | Krum                    |
| 5  | Trimmed Mean            |
| 6  | Trimmed Median          |
| 7  | Combined Cosine Hamming |
| 8  | Norm Bounding Linf      |

In order to instantiate a contract you need to respect some rules depending on the method used to detect malicious inputs. Therefore, you need to fully understand how these techniques behave.\
You can find [here](TECHNIQUES.md) a full explanation these techniques and the related contract instantiation. 

### Queries

| Name                   | Result                                    | Explanation                                                        |
|------------------------|-------------------------------------------|--------------------------------------------------------------------|
| get_threshold          | threshold : i32                           | Value of threshold                                                 |
| get_current_epoch      | buffer_id : i32 global_model : Vec\<i32\> | ID of the current buffer and global model                          |
| get_active             | is_active : bool                          | Whether the contract have been deactivated or not                  |
| get_trim_k             | trim_k : i32                              | Value of trim_k                                                    |
| get_aggregation_method | name : String                             | Name of the aggregation technique                                  |
| get_invalid_metrics    | invalid_metrics : Vec\<i32\>              |   Computed metric for rejected vectors                                                                 |
| get_user_list          | users : Vec\<String\>                     | List of users' public addresses                                    |
| get_vector_size        | vector_size : i64                         | Size of the vectors to send                                        |
| get_buffer_size        | buffer_size : i64                         | Size of the buffer, number of vector to send before an aggregation |

### Transactions

#### Send Vector

Main transaction to send a vector.

| Parameter | Type       |
|-----------|------------|
| buffer_id | i32        |
| segment   | i32        |
| vector    | Vec\<i32\> |

- To send a vector, the wallet performing the transaction should be in the list of users.
- `buffer_id` shoud be set to the current ID which can be retrieved with the query `get_current_epoch`.
- A wallet can only send a vector once per buffer
- Vectors can be sent in segments and will be reassembled in the order of `segment`
- `segment` value should be unique per user per buffer.
- If the size of the vector after being reassembled exceed `vector_size`, the vector will be deleted.

Aggregation:

If the buffer reaches its maximum capacity, the aggregation will be performed accorded to the choosed technique. All the details are provided [here](TECHNIQUES.md).

After the aggregation, the buffer is emptied, the ID of the buffer is incremented, all partial vectors are deleted.

#### Deactivate Contract

Deactivate the contrat.

*No parameter.*

A deactivated contract can't be interacted with. All queries and transactions are disabled excepted `get_active`.

- This transaction can only be performed by the **owner** of the contract.


#### Add User

Add an address to the allowed users.

| Parameter | Type   |
|-----------|--------|
| address   | String |


- An address can't be added twice
- If the size of the buffer is less than the number of users divided by two, it will be increased.
- This transaction can only be performed by the **owner** of the contract.

#### Revoke User

Remove an address from the allowed users.

| Parameter | Type   |
|-----------|--------|
| address   | String |

- This transaction can only be performed by the **owner** of the contract.

#### Set Buffer Size

Set the size of the buffer.

| Parameter | Type |
|-----------|------|
| size      | i64  |

- The size should be greater or equal to the number of users divided by two
- This transaction can only be performed by the **owner** of the contract.