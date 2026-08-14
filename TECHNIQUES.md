# Contract techniques
This documents presents the implemented techniques in the contract source code for the mailicous input detection.


---

[TOC]

---

# Working techniques

## Norm_Bounding_Linf
This method detects the malicious inputs using the infinity norm: 
$$ \| \mathbf{v} \|_{\infty} = \max_{i} |v_i| $$ 

### Malicious detection
Each time a vector is sent, the contract computes its $ \| \mathbf{.} \|_{\infty}$ and compares it to the contract's threshold.\
$\qquad$ - $ \| \mathbf{v} \|_{\infty} > threshold \Longrightarrow \mathbf{v}$   is rejected\
$\qquad$ - $ \| \mathbf{v} \|_{\infty} \leq threshold \Longrightarrow \mathbf{v} $  is accepted

Once the vector is accepted, it is stored in the buffer. Then, after enough accepted vectors to fill the buffer, the global model and the threshold are updtaed.\
The global model becomes the **mean** of the stored vectors.\
The threshold becomes **twice the mean** of the stored vectors' $ \| \mathbf{.} \|_{\infty}$. This value is adjustable in the `update_threshold` method in the [techniques.rs](src/techniques.rs) source file.

### Instantiation requirement
Instantiating a contract with this methods requires to have:\
$\qquad$ - The aggregation code **8**.\
$\qquad$ - An **empty** reference vector.\
$\qquad$ - A null trim_k value.\
$\qquad$ - A null nb_malicious value.\
$\qquad$ - Vector_size, buffer_size, threshold and users adapted to your case.

```bash
secretcli tx compute instantiate <CODE_ID> '{"threshold": <INTEGER>, "reference_vector": [], "aggregation": 8, "trim_k": 0, "users": <USER LIST>, "vector_size": <INTEGER>, "buffer_size": <INTEGER>, "nb_malicious": 0}' --from <WALLET_LABEL> --label contract -y
```

## Krum
This method detects the malicious inputs using the squarred norm 2: 
$$ \| \mathbf{v} \|_2^2 = \sum_{i} v_i^2 $$ 

### Malicious detection
Each time a vector is sent, the contract stores it.
When enough vectors has been sent and the buffer is full, the malicious detection begins.
The Krum technique will choose one of the sent vector as the new global model.\
To do so, the contracts will compute every squarred norm 2 distance between stored vectors:
$$ \| \mathbf{v - u} \|_2^2 = \sum_{i} (v_i - u_i)^2 $$ 
Then, the contract will compute a score per vector.
But first lets define a set.\
Lets define $C_v$ the *closest* vector from v. $C_v$ is made up of vectors which are the **(buffer_size - nb_malicious - 2)** closest from $\mathbf{v}$. Which means, having the smallest distance with $\mathbf{v}$.

$$ \mathbf{v_{score}} = \sum_{u \in C_v} \| \mathbf{v - u}\|_2^2 $$

The new global model will be the one with the smallest score.
You can find an example below:
<img src="images/krum_example.png" alt="krum example" width="100%" 
height="auto">

Having a buffer size of 6 vectors, the new global model will be the fifth vector. Per vector we get rid of 3 "distance": **(buffer_size - nb_malicious - 2) = 6 - 1 - 2 = 3** (3 red cells per line).

### Instantiation requirement
Instantiating a contract with this methods requires to have:\
$\qquad$ - The aggregation code **4**.\
$\qquad$ - An **empty** reference vector.\
$\qquad$ - A null threshold value.\
$\qquad$ - A null trim_k value.\
$\qquad$ - Vector_size, buffer_size, nb_malicious and users adapted to your case.

However you have to respect this condition:\
nb_malicious + 2 $\geq$ buffer_size

```bash
secretcli tx compute instantiate <CODE_ID> '{"threshold": 0, "reference_vector":  [], "aggregation": 4, "trim_k": 0, "users": <USER LIST>, "vector_size": <INTEGER>, "buffer_size": <INTEGER>, "nb_malicious": <INTEGER>}' --from <WALLET_LABEL> --label contract -y
```

## Trimmed_Mean
This method detects the malicious inputs using the mean: 
$$ \overline{\mathbf{v}} = \frac{1}{n} \sum_{i=1}^{n} v_i$$ 

### Malicious detection
Each time a vector is sent, the contract stores it.
When enough vectors has been sent and the buffer is full, the malicious detection begins.
The Trrimed_mean method will choose the mean of each parameter of the stored vectors as parameters for the new global model.
But to avoid malicious inputs, the contract will get rid of some values before computing the mean per parameter.\
For each parameter, the mean is computed on $n-2k$ value, getting rid of the **k-highest** values and the **k-lowest** values.

You can find an example below:
<img src="images/trimmed_mean_example.png" alt="trimmed mean example" width="100%" 
height="auto">
Here the buffer size is 7, and the trim_k value is 2. So we get rid of $2k = 2*2=4$  values. Then we compute the mean on the 3 remaining values.

### Instantiation requirement
Instantiating a contract with this methods requires to have:\
$\qquad$ - The aggregation code **5**.\
$\qquad$ - An **empty** reference vector.\
$\qquad$ - A null threshold value.\
$\qquad$ - A null nb_malicious value.\
$\qquad$ - Vector_size, buffer_size, trim_k and users adapted to your case.

However you have to respect these conditions:\
$\qquad$ - trim_k  < nb_malicious\
$\qquad$ - 2 * trim_k  $\geq$ vector_size



```bash
secretcli tx compute instantiate <CODE_ID> '{"threshold": 0, "reference_vector": [], "aggregation": 5, "trim_k": <INTEGER>, "users": <USER LIST>, "vector_size": <INTEGER>, "buffer_size": <INTEGER>, "nb_malicious": 0}' --from <WALLET_LABEL> --label contract -y
```

## Median

This method detects the malicious inputs using the median: 
$$ \text{med}(\mathbf{v}) = 
\begin{cases} 
v_{(n+1)/2} & \text{if } n \text{ is odd} \\ 
\frac{v_{n/2} + v_{n/2+1}}{2} & \text{if } n \text{ is even}
\end{cases}$$ 

### Malicious detection
Each time a vector is sent, the contract stores it.
When enough vectors has been sent and the buffer is full, the malicious detection begins.
The Median method will choose the median of each parameter of the stored vectors as parameters for the new global model.

### Instantiation requirement
Instantiating a contract with this methods requires to have:\
$\qquad$ - The aggregation code **6**.\
$\qquad$ - An **empty** reference vector.\
$\qquad$ - A null threshold value.\
$\qquad$ - A null nb_malicious value.\
$\qquad$ - A null trim_k value.\
$\qquad$ - Vector_size, buffer_size, and users adapted to your case.

```bash
secretcli tx compute instantiate <CODE_ID> '{"threshold": 0, "reference_vector": [], "aggregation": 6, "trim_k": 0, "users": <USER LIST>, "vector_size": <INTEGER>, "buffer_size": <INTEGER>, "nb_malicious": 0}' --from <WALLET_LABEL> --label contract -y
```

# To-be-completed techniques

## Norm_Bounding_L2
This method detects the malicious inputs using the squarred norm $L_2$: 
$$ \| \mathbf{v} \|_2^2 = \sum_{i} v_i^2 $$ 

### Malicious detection
Each time a vector is sent, the contract computes its $ \| \mathbf{.} \|_2^2$ and compares it to the contract's threshold.\
$\qquad$ - $ \| \mathbf{v} \|_2^2 > threshold \Longrightarrow \mathbf{v}$   is rejected\
$\qquad$ - $ \| \mathbf{v} \|_2^2 \leq threshold \Longrightarrow \mathbf{v} $  is accepted

Once the vector is accepted, it is stored in the buffer. Then, after enough accepted vectors to fill the buffer, the global model and the threshold are updtaed.\
The global model becomes the **mean** of the stored vectors.\
The threshold becomes **twice the mean** of the stored vectors' $ \| \mathbf{.} \|_2^2 $. This value is adjustable in the `update_threshold` method in the [techniques.rs](src/techniques.rs) source file.

### Instantiation requirement
Instantiating a contract with this methods requires to have:\
$\qquad$ - The aggregation code **1**.\
$\qquad$ - An **empty** reference vector.\
$\qquad$ - A null trim_k value.\
$\qquad$ - A null nb_malicious value.\
$\qquad$ - Vector_size, buffer_size, threshold and users adapted to your case.

```bash
secretcli tx compute instantiate <CODE_ID> '{"threshold": <INTEGER>, "reference_vector": [], "aggregation": 1, "trim_k": 0, "users": <USER LIST>, "vector_size": <INTEGER>, "buffer_size": <INTEGER>, "nb_malicious": 0}' --from <WALLET_LABEL> --label contract -y
```

### Issue

## Cosine_Similarity
This method detects the malicious inputs is based on the cosine similarity. However, floats have to be avoided in blockchain projects, so we adapted the metric: 
$$ \cos \theta = \frac{\sum_{i=1}^{n} u_i v_i}{\sqrt{\sum_{i=1}^{n} u_i^2} \sqrt{\sum_{i=1}^{n} v_i^2}} $$ 

$$ metric = \frac{\sum_{i=1}^{n} u_i v_i}{\sum_{i=1}^{n} u_i^2 \sum_{i=1}^{n} v_i^2} $$ 

Moreover, what's important here (as soon as the metric is not anymore normed) is the sign of the metric. Therefore the metric can be simplified again to the dot product.

$$ (u \cdot v) = \sum_{i=1}^{n} u_i v_i$$ 

### Malicious detection
Each time a vector is sent, the contract computes its **dot product** with the reference vector and compares it to the contract's threshold which as to be set to 0 in order to check the sign of the dot product.\
$\qquad$ - $ (\mathbf{v} \cdot ref) < 0 \Longrightarrow \mathbf{v}$   is rejected\
$\qquad$ - $ (\mathbf{v} \cdot ref) \geq 0 \Longrightarrow \mathbf{v} $  is accepted

Once the vector is accepted, it is stored in the buffer. Then, after enough accepted vectors to fill the buffer, the global model is updated.\
The global model becomes the **mean** of the stored vectors.

### Instantiation requirement
Instantiating a contract with this methods requires to have:\
$\qquad$ - The aggregation code **2**.\
$\qquad$ - A null threshold value.\
$\qquad$ - A null trim_k value.\
$\qquad$ - A null nb_malicious value.\
$\qquad$ - Vector_size, buffer_size, reference_vector and users adapted to your case.

```bash
secretcli tx compute instantiate <CODE_ID> '{"threshold": 0, "reference_vector": <VECTOR>, "aggregation": 2, "trim_k": 0, "users": <USER LIST>, "vector_size": <INTEGER>, "buffer_size": <INTEGER>, "nb_malicious": 0}' --from <WALLET_LABEL> --label contract -y
```

### Issue
The source code has to be adapted for this technique, because an error occurs when the buffer is full and the aggregation needed to be done. Indeed, when testing, the last client to send a vector will see his vector rejected because the transactions is too costly for the network.

<samp>
Error while sending segment 0, 2000000000uscrt is smaller than 2500000000uscrt: insufficient funds: insufficient funds
</samp>

And it is not a issue of wallet balance.

## Hamming_Distance
This method detects the malicious inputs using the hamming distance:
$$ d_H(v, u) = \sum_{i=1}^{n} \delta(v_{i}, u_{i}) $$
where
$$ \delta(v_{i}, u_{i}) = 
\begin{cases} 
0 & \text{if } v_{i} = u_{i} \\ 
1 & \text{otherwise} 
\end{cases}$$ 

### Malicious detection
Each time a vector is sent, the contract computes its hamming distance with the reference vector ($ d_H(v, ref)$) and compares it to the contract's threshold.

$\qquad$ - $ d_H(v, ref) > threshold \Longrightarrow \mathbf{v}$   is rejected\
$\qquad$ - $ d_H(v, ref) \leq threshold \Longrightarrow \mathbf{v} $  is accepted

Once the vector is accepted, it is stored in the buffer. Then, after enough accepted vectors to fill the buffer, the global model is updated.\
The global model becomes the **mean** of the stored vectors.

### Instantiation requirement
Instantiating a contract with this methods requires to have:\
$\qquad$ - The aggregation code **3**.\
$\qquad$ - A null trim_k value.\
$\qquad$ - A null nb_malicious value.\
$\qquad$ - Vector_size, buffer_size, reference_vector, threshold and users adapted to your case.

```bash
secretcli tx compute instantiate <CODE_ID> '{"threshold": <INTEGER>, "reference_vector": <VECTOR>, "aggregation": 3, "trim_k": 0, "users": <USER LIST>, "vector_size": <INTEGER>, "buffer_size": <INTEGER>, "nb_malicious": 0}' --from <WALLET_LABEL> --label contract -y
```

### Issue
The source code has to be adapted for this technique, because an error occurs when the buffer is full and the aggregation needed to be done. Indeed, when testing, the last client to send a vector will see his vector rejected because the transactions is too costly for the network.

<samp>
Error while sending segment 0, 2000000000uscrt is smaller than 2500000000uscrt: insufficient funds: insufficient funds
</samp>

And it is not a issue of wallet balance.

## Combined_Cosine_Hamming
This method was used to combine clipping method with cosine_similarity method as explained [above](#cosine_similarity).

To understand the details of this method, please refer to this paper:
>Nguyen, Thien Duc, et al. "{FLAME}: Taming backdoors in federated learning." 31st USENIX Security Symposium (USENIX Security 22). 2022.

Refer to part *4.3 FLAME Design*, and look at the *Algorithm 1 FLAME*.\
The clipping method is from *line 10* to *line 14* of this algorithm. But it uses logarithm and exponential function. Once again, we have to avoid using floats in blockchain.
This could be by pass by using [Decimal library](https://docs.rs/secret-cosmwasm-std/latest/secret_cosmwasm_std/struct.Decimal.html) and Uint type, but need more investigation on it.

For the moment the technique is partially implemented in the branch combined_technique.