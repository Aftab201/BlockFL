#![allow(warnings)]
#![allow(unused)]

use cosmwasm_std::Api;

use crate::state::Entry;

#[derive(PartialEq)]
pub enum Methods {
    Norm_Bounding_L2 = 1,
    Norm_Bounding_Linf = 8,
    Cosine_Similarity = 2,
    Hamming_Distance = 3,
    Krum = 4,
    Trimmed_Mean = 5,
    Median = 6,
    Combined_Cosine_Hamming = 7,
}

impl From<i32> for Methods {
    fn from(value: i32) -> Self {
        match value {
            1 => Methods::Norm_Bounding_L2,
            8 => Methods::Norm_Bounding_Linf,
            2 => Methods::Cosine_Similarity,
            3 => Methods::Hamming_Distance,
            4 => Methods::Krum,
            5 => Methods::Trimmed_Mean,
            6 => Methods::Median,
            7 => Methods::Combined_Cosine_Hamming,
            _ => panic!("Invalid method number"),
        }
    }
}

impl Methods {
    pub fn get_method_fn(
        value: Self,
    ) -> fn(api: &dyn Api, vector1: Vec<i32>, _vector2: Vec<i32>, _k_trim: i32) -> i32 {
        match value {
            Methods::Norm_Bounding_L2 => norm_bounding_L2,
            Methods::Norm_Bounding_Linf => norm_bounding_Linf,
            Methods::Cosine_Similarity => cosine_similarity,
            Methods::Hamming_Distance => hamming_distance,
            Methods::Combined_Cosine_Hamming => combined_cosine_hamming,
            _ => panic!("Unknown techniques or techniques used after full buffer"),
        }
    }

    pub fn get_method_name(value: Self) -> String {
        match value {
            Methods::Norm_Bounding_L2 => String::from("norm bounding_L2"),
            Methods::Norm_Bounding_Linf => String::from("norm bounding_Linf"),
            Methods::Cosine_Similarity => String::from("cosine similarity"),
            Methods::Hamming_Distance => String::from("hamming distance"),
            Methods::Krum => String::from("krum"),
            Methods::Trimmed_Mean => String::from("trimmed mean"),
            Methods::Median => String::from("median"),
            Methods::Combined_Cosine_Hamming => String::from("combined cosine hamming"),
            _ => String::from("Unknown techniques"),
        }
    }

    pub fn get_method_from_str(value: &str) -> Self {
        match value {
            "norm_bounding_L2" => Methods::Norm_Bounding_L2,
            "norm_bounding_Linf" => Methods::Norm_Bounding_Linf,
            "cosine_similarity" => Methods::Cosine_Similarity,
            "hamming_distance" => Methods::Hamming_Distance,
            "krum" => Methods::Krum,
            "trimmed_mean" => Methods::Trimmed_Mean,
            "median" => Methods::Median,
            "combined_cosine_hamming" => Methods::Combined_Cosine_Hamming,
            _ => panic!("Unknown techniques"),
        }
    }

    pub fn get_global_computation(
        value: Self,
    ) -> fn(api: &dyn Api, entries: Vec<Entry>, nb_malicious: i32, trim_k: i32) -> Vec<i32> {
        match value {
            Methods::Krum => compute_global_krum,
            Methods::Trimmed_Mean => compute_global_trimmed_mean,
            Methods::Median => compute_global_median,
            _ => panic!("Unknown techniques"),
        }
    }

    pub fn value(&self) -> i32 {
        match self {
            Methods::Norm_Bounding_L2 => 1,
            Methods::Norm_Bounding_Linf => 8,
            Methods::Cosine_Similarity => 2,
            Methods::Hamming_Distance => 3,
            Methods::Krum => 4,
            Methods::Trimmed_Mean => 5,
            Methods::Median => 6,
            Methods::Combined_Cosine_Hamming => 7,
        }
    }
}

//Techniques methods

pub fn norm_bounding_L2(api: &dyn Api, vector1: Vec<i32>, _vector2: Vec<i32>, _k_trim: i32) -> i32 {
    //Technique that check if the L2-norm of a vector is greater than a bound.
    let mut norm_squared = 0;

    for value in vector1 {
        norm_squared += value * value;
    }

    norm_squared
}

pub fn norm_bounding_Linf(api: &dyn Api, vector1: Vec<i32>, _vector2: Vec<i32>, _k_trim: i32) -> i32 {
    //Technique that check if the Linf-norm of a vector is greater than a bound.
    let mut norme = 0;

    for element in vector1 {
        let abs_element = element.abs();
        if abs_element > norme {
            norme = abs_element;
        }
    }

    norme
}

pub fn cosine_similarity(api: &dyn Api, vector1: Vec<i32>, vector2: Vec<i32>, _k_trim: i32) -> i32 {
    // It gives cosine similarity not normalised, so we only care about signed.
    // Vector accepted if in the same dir than the ref.
    let dot_product: i32 = vector1
        .iter()
        .zip(vector2.iter())
        .map(|(&a, &b)| a * b)
        .sum::<i32>();
    //api.debug(format!("dot_product : {:?}", dot_product).as_str());

    dot_product
}


pub fn hamming_distance(api: &dyn Api, vector1: Vec<i32>, vector2: Vec<i32>, _k_trim: i32) -> i32 {
    //Technique that compute the hamming_distance between the 2 vectors to check if it is greater than the threshold or not.
    let mut distance = 0;

    for (val1, val2) in vector1.into_iter().zip(vector2.into_iter()) {
        let mut v = (val1 ^ val2).abs();
        while v != 0 {
            distance += v & 1;
            v >>= 1;
        }
    }

    distance
}

pub fn krum(api: &dyn Api, vector1: Vec<i32>, vector2: Vec<i32>, _k_trim: i32) -> u128 {
    //Technique that compute the sum of squares between the 2 vectors to check if it is greater than the threshold or not.
    let mut sum_of_squares: u128 = 0;
    for i in 0..vector1.len() {
        let diff = vector1[i] - vector2[i];
        sum_of_squares += (diff.abs() * diff.abs()) as u128;
    }
    sum_of_squares
}

pub fn combined_cosine_hamming(api: &dyn Api, vector1: Vec<i32>, vector2: Vec<i32>, _k_trim: i32) -> i32 {
    0
}

//not tested yet
fn compute_mean(vector: Vec<i32>) -> i32 {
    if vector.len() == 0{
        return 0;
    }
    let mut sum: i32 = vector.iter().sum();
    sum = sum*10 + 5* (vector.len() as i32);
    let mean = sum / 10 / vector.len()  as i32;
    return mean;
}

fn compute_median(vector: Vec<i32>) -> i32 {
    let length = vector.len();

    if length == 0 {
        panic!("Empty vector, the median can't be computed");
    }
    println!("{}", "vector");
    println!("{:?}", vector);
    if length % 2 != 0 {
        return vector[length / 2];
    } else {
        let middle_left = vector[length / 2 - 1];
        let middle_right = vector[length / 2];
        let corrected_ml = middle_left*10 +5;
        let corrected_mr = middle_right*10 +5;
        return (corrected_ml + corrected_mr) / 2 / 10;
    }
}

pub fn compute_global_krum(api: &dyn Api, entries: Vec<Entry>, nb_malicious: i32, trim_k: i32) -> Vec<i32> {
    let size = entries.len();
    let line0: Vec<u128> = vec![0; size];
    let mut krum_grid: Vec<Vec<u128>> = vec![line0; size];
    //compute grid of square euclidean distance between vectors
    for i in 0..size {
        for j in (i + 1)..size {
            let distance = krum(api, entries[i].vector.clone(), entries[j].vector.clone(), 0);
            krum_grid[i][j] = distance;
            krum_grid[j][i] = distance;
        }
    }

    println!("krum_grid : {:?}", krum_grid.clone());
    //subsize = number of smallest distance to keep (n-f-2).
    //We don't care of the vector distance with itself, because it is nulll, so the score (+0) will not be impacted.
    let subsize = size - nb_malicious as usize - 2;
    let mut min: u128 = u128::MAX;
    let mut score = 0;
    let mut index = 0;
    let mut i = 0;
    //sort the grid and compute the sum of smallest values
    for line in &mut krum_grid {
        line.sort();

        //split_at(0) => left = []
        let (left, _) = line.split_at(subsize);
        score = sum_vector(left.to_vec());
        //println!("{}", score);
        if score < min {
            min = score;
            index = i;
        }
        i += 1;
    }

    let global_model = entries[index].vector.clone();

    return global_model;
}


pub fn compute_global_trimmed_mean(
    api: &dyn Api,
    entries: Vec<Entry>,
    nb_malicious: i32,
    trim_k: i32,
) -> Vec<i32> {
    let vector_size = entries[0].vector.len();
    let nb_vectors = entries.len();
    let mut param_grid: Vec<Vec<i32>> = vec![vec![]; vector_size];
    let mut global_model: Vec<i32> = vec![];

    //Get local params in lists
    for entry in entries {
        for i in 0..entry.vector.len() {
            param_grid[i].push(entry.vector[i]);
        }
    }

    //Sort every params and get rid of 2k
    //Compute the mean of n-2k
    let smallest_index = nb_vectors - trim_k as usize;
    for line in &mut param_grid {
        line.sort();

        //split_at(0) => left = []
        let (smallest, _) = line.split_at(smallest_index);
        let (_, middle) = smallest.split_at(trim_k as usize);

        global_model.push(compute_mean(middle.to_vec()));
    }
    return global_model;
}


pub fn compute_global_median(
    api: &dyn Api,
    entries: Vec<Entry>,
    nb_malicious: i32,
    trim_k: i32,
) -> Vec<i32> {    
    let vector_size = entries[0].vector.len();
    let nb_vectors = entries.len();
    let mut param_grid: Vec<Vec<i32>> = vec![vec![]; vector_size];
    let mut global_model: Vec<i32> = vec![];

    //Get local params in lists
    for entry in entries {
        for i in 0..entry.vector.len() {
            param_grid[i].push(entry.vector[i]);
        }
    }

    //Sort every params and get rid
    //Compute the median
    let smallest_index = nb_vectors - trim_k as usize;
    for line in &mut param_grid {
        line.sort();

        global_model.push(compute_median(line.to_vec()));
    }
    return global_model;
}

fn sum_vector(vec: Vec<u128>) -> u128 {
    let mut sum = 0;
    let n = vec.len();
    for &num in &vec {
        sum += num/(n as u128);
    }
    sum
}

impl Methods{

    pub fn update_threshold(reference_vector: Vec<i32>, valid_entries: Vec<Entry>) -> i32 {
        let size = valid_entries.len();
        let mut vec: Vec<i32> = vec![];
        for i in 0..size {
            vec.push(valid_entries[i].technique_data.clone());
        }
        let mean = compute_mean(vec);
        return 2*mean;
    }

}