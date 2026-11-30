// Uses every feature in the brief. Must compile with 0 errors.

const int LIMIT = 10;
float rate = 1.5;

int add(int a, int b) {
    return a + b;
}

float average(int total, int count) {
    float result = (float) total / count;
    return result;
}

bool isEven(int n) {
    return n % 2 == 0;
}

char grade(int marks) {
    char g = 'F';
    if (marks >= 85) {
        g = 'A';
    } else if (marks >= 70) {
        g = 'B';
    } else if (marks >= 50) {
        g = 'C';
    } else {
        g = 'F';
    }
    return g;
}

int main() {
    int sum = 0;
    int i = 0;
    bool done = false;

    for (int k = 0; k < LIMIT; k = k + 1) {
        if (isEven(k) && !done) {
            sum = add(sum, k);
        }
    }

    while (i < 5 || done) {
        i = i + 1;
        if (i == 4) {
            done = true;
        }
    }

    float avg = average(sum, LIMIT);
    float scaled = avg * rate + (-2);
    int rounded = (int) scaled;
    char g = grade(rounded);
    return 0;
}
