// EXPECT: Semantic line 5, Semantic line 6, Semantic line 7, Semantic line 8, Semantic line 9
int main() {
    int a = 5;
    bool flag = true;
    int x = 3.7;
    int y = a + flag;
    float z = a % 2.0;
    if (a) { a = 1; }
    flag = a && flag;
    return 0;
}
