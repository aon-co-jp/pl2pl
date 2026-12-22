# RMojo-Memory

RMojo-Memory সীমাবদ্ধ বাইট-বাফারের জন্য Rust লাইব্রেরি, যার স্থিতিশীল C ABI পূর্ণসংখ্যা হ্যান্ডেল ব্যবহার করে। প্রোগ্রামগুলো কেবল হ্যান্ডেল, অফসেট, মান ও দৈর্ঘ্য আদান-প্রদান করে; কলারের কাঁচা পয়েন্টার Rust-এ পাঠানো হয় না। সমর্থিত মেমরি অপারেশনের সাধারণ চুক্তি হিসেবে pl2pl এই ABI ব্যবহার করে।

## ভাষাভিত্তিক ইন্টারফেস

নিচের পরীক্ষায় Rust, Python 3, RMojo, C, C++, C#, F#, PHP, Perl, Ruby এবং GnuCOBOL চালানো হয়েছে। Linux-এ Modular Mojo 1.3.0 `OwnedDLHandle` দিয়ে Rust লাইব্রেরি লোড করেছে। VC++-এর হেডার ও উদাহরণ আছে, তবে MSVC পরীক্ষা করা হয়নি। Java, Go এবং অন্যান্য ABI পথ শুধু নথিভুক্ত।

## অপারেশন ও সীমা

- বরাদ্দ ও মুক্তি, পূরণ, ওভারল্যাপহীন কপি, ওভারল্যাপ-নিরাপদ সরানো, বাইট তুলনা এবং little-endian `u32` পড়া/লেখা।
- প্রতি বাফারে সর্বোচ্চ 20,000,000 বাইট, মোট 64 MiB এবং 4,096টি হ্যান্ডেল।
- `memcpy` ওভারল্যাপ করা অঞ্চল প্রত্যাখ্যান করে; ওভারল্যাপ হতে পারে এমন ক্ষেত্রে `memmove` ব্যবহার করুন। `memcmp` -1, 0 বা 1 ফেরায়।
- ABI কাঁচা Rust পয়েন্টার, `MaybeUninit` বা যাচাইহীন লেআউট কাস্ট প্রকাশ করে না। প্রতিটি বাফার `free` দিয়ে মুক্ত করুন।

## বিল্ড ও পরীক্ষা

```sh
cargo test --locked
cargo build --release --locked
python -m unittest -v test_memory.py
```

লাইব্রেরি পরীক্ষা WSL Ubuntu 24.04-এ চালানো হয়েছে। Mojo 1.3.0 `OwnedDLHandle` দিয়ে Rust `cdylib` লোড করে `90`, `-1`, `120`, `305419896` প্রিন্ট করেছে। pl2pl-এর দুই-ইনপুট ম্যাট্রিক্স Python, Rust, RMojo, C, C++, C#, F#, PHP, Perl, Ruby এবং GnuCOBOL-এ পাস করেছে; অফিসিয়াল Mojo কম্পাইলার দিয়ে জেনারেটেড কোড কম্পাইল করা হয়নি। VC++, Java, Go ও অন্যান্য প্ল্যাটফর্ম এখনও যাচাই করা হয়নি।

[README.md](README.md), [README.japan.md](README.japan.md), [AGENTS.md](AGENTS.md), [POLICY.md](POLICY.md), [PORTING.md](PORTING.md) এবং [RESUME.md](RESUME.md) দেখুন।
