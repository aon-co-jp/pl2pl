Rails.application.routes.draw do
  root 'home#index'
  namespace :api do
    resources :posts, only: [:index, :show] do
      resources :comments, only: %i[create]
    end
  end
end
