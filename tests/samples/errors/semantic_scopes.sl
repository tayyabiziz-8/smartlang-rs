// EXPECT: Semantic line 5, Semantic line 6, Semantic line 10, Semantic line 12
int main() {
    int a = 1;
    const int MAX = 5;
    int a = 2;
    MAX = 10;
    {
        int inner = 3;
    }
    inner = 4;
    for (int i = 0; i < 3; i = i + 1) { a = a + i; }
    a = i;
    return 0;
}
