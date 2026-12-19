"""Local, trusted example. No remote model loading or user-selected code."""
import math
import sys
from functools import lru_cache


@lru_cache(maxsize=1)
def _iris():
    from sklearn.datasets import load_iris
    from sklearn.tree import DecisionTreeClassifier
    iris = load_iris()
    return DecisionTreeClassifier(random_state=42).fit(iris.data, iris.target), iris.target_names


def predict(model, features):
    if model != "iris":
        raise ValueError("unknown model")
    if len(features) != 4 or not all(type(x) in (float, int) and 0 <= x <= 100 and math.isfinite(x)
                                     for x in features):
        raise ValueError("expected four finite measurements in cm (0..100)")
    estimator, labels = _iris()
    return str(labels[estimator.predict([features])[0]])


if __name__ == "__main__":
    try:
        if len(sys.argv) != 6:
            raise ValueError("usage: infer.py iris sepal_length sepal_width petal_length petal_width")
        print(predict(sys.argv[1], [float(x) for x in sys.argv[2:]]))
    except ValueError as error:
        sys.exit(str(error))
