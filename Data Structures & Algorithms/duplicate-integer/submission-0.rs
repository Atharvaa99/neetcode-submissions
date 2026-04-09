impl Solution {
    pub fn has_duplicate(nums: Vec<i32>) -> bool {
        let mut v: Vec<i32> = Vec::new();
        for i in &nums {
            if v.contains(i){
                return true;
            }else{
                v.push(*i);
            }
        }
        return false;
    }
}
