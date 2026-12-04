#include "crow.h"

int main() {
    crow::SimpleApp app;
    CROW_ROUTE(app, "/cpp/add/<int>")([](int a){ return ""; });
}
