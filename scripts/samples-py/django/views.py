from django.http import HttpResponse, JsonResponse


def hello(request):
    return HttpResponse("HELLO")


def add(request, n):
    return JsonResponse({"result": n + 1})
