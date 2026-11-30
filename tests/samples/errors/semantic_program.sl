// EXPECT: Semantic line 1, Semantic line 6, Semantic line 9
int five() {
    return 5;
}

int g = five();

char next(char c) {
    return c + 1;
}
