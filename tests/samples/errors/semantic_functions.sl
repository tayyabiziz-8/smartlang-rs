// EXPECT: Semantic line 4, Semantic line 6, Semantic line 12, Semantic line 13, Semantic line 14
int square(int n) {
    int r = n * n;
    return true;
}
float noReturn(float x) {
    x = x + 1.0;
}

int main() {
    int a = square(3);
    int b = square(1, 2);
    int c = square(true);
    int d = cube(3);
    return 0;
}
