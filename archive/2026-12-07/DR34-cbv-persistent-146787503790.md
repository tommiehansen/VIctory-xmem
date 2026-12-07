# DR XXXIV persistent queue CBV timing

CI47864626894 job146787503790. Exact 5600; actual A/B and byte-identical A/A, 19/128 repeated dispatches. Positive timings are not title frame-scheduler qualification.

```text
DR34_CBV_PAIR case=4 batch=19 pair=1 record_us=14.500,16.400 submit_us=32.100,31.600 fence_us=122.300,123.300 tail_us=154.500,155.000 gpu_us=90.300,91.900
DR34_CBV_PAIR case=4 batch=19 pair=2 record_us=14.100,14.600 submit_us=31.500,30.400 fence_us=141.700,135.200 tail_us=173.200,165.600 gpu_us=110.500,90.800
DR34_CBV_PAIR case=4 batch=19 pair=3 record_us=15.700,18.900 submit_us=33.900,41.400 fence_us=157.000,121.100 tail_us=190.900,162.600 gpu_us=117.300,82.500
DR34_CBV_PAIR case=4 batch=19 pair=4 record_us=15.300,13.900 submit_us=33.200,30.400 fence_us=124.400,128.100 tail_us=157.700,158.600 gpu_us=86.600,95.800
DR34_CBV_PAIR case=4 batch=19 pair=5 record_us=14.200,13.700 submit_us=31.300,30.500 fence_us=123.800,136.100 tail_us=155.100,166.700 gpu_us=88.900,83.800
DR34_CBV_PAIR case=4 batch=19 pair=6 record_us=13.800,13.700 submit_us=30.300,30.200 fence_us=132.700,115.800 tail_us=163.100,146.000 gpu_us=88.700,89.700
DR34_CBV_PAIR case=4 batch=19 pair=7 record_us=14.400,14.400 submit_us=31.500,31.000 fence_us=119.600,136.000 tail_us=151.100,167.000 gpu_us=95.000,90.900
DR34_CBV_PAIR case=4 batch=19 pair=8 record_us=13.900,13.400 submit_us=31.000,53.300 fence_us=127.400,92.500 tail_us=158.400,145.800 gpu_us=89.800,90.600
DR34_CBV_PAIR case=4 batch=19 pair=9 record_us=13.500,13.700 submit_us=30.500,30.600 fence_us=132.900,130.200 tail_us=163.500,160.900 gpu_us=90.500,84.900
DR34_CBV_PAIR case=4 batch=19 pair=10 record_us=14.400,13.200 submit_us=30.800,30.400 fence_us=133.500,128.300 tail_us=164.500,158.800 gpu_us=90.600,87.500
DR34_CBV_PAIR case=4 batch=19 pair=11 record_us=13.800,14.300 submit_us=30.100,32.300 fence_us=120.100,118.600 tail_us=150.300,151.100 gpu_us=88.600,89.200
DR34_CBV_PAIR case=4 batch=19 pair=12 record_us=35.200,15.000 submit_us=39.800,34.700 fence_us=122.400,133.700 tail_us=162.300,168.400 gpu_us=94.300,90.600
DR34_CBV_PAIR case=4 batch=19 pair=13 record_us=22.600,14.500 submit_us=38.500,34.500 fence_us=157.700,133.300 tail_us=196.400,167.800 gpu_us=87.500,100.900
DR34_CBV_PAIR case=4 batch=19 pair=14 record_us=16.900,15.000 submit_us=37.000,31.300 fence_us=142.800,141.500 tail_us=179.800,172.800 gpu_us=97.800,101.300
DR34_CBV_PAIR case=4 batch=19 pair=15 record_us=13.600,15.100 submit_us=29.900,33.500 fence_us=127.800,135.400 tail_us=157.700,169.000 gpu_us=95.000,97.200
DR34_CBV_PAIR case=4 batch=19 pair=16 record_us=13.700,13.800 submit_us=30.600,29.900 fence_us=132.600,125.100 tail_us=163.300,155.000 gpu_us=88.100,83.600
DR34_CBV_PAIR case=4 batch=19 pair=17 record_us=13.900,14.300 submit_us=31.000,31.300 fence_us=124.000,120.900 tail_us=155.000,152.300 gpu_us=89.900,82.300
DR34_CBV_PAIR case=4 batch=19 pair=18 record_us=13.800,13.500 submit_us=30.100,30.200 fence_us=131.400,121.100 tail_us=161.700,151.300 gpu_us=100.100,93.900
DR34_CBV_PAIR case=4 batch=19 pair=19 record_us=14.200,14.100 submit_us=29.400,30.500 fence_us=110.400,119.800 tail_us=139.800,150.400 gpu_us=77.800,89.000
DR34_CBV_PAIR case=4 batch=19 pair=20 record_us=14.000,13.400 submit_us=31.800,30.300 fence_us=132.100,120.600 tail_us=163.900,151.000 gpu_us=89.400,88.900
DR34_CBV_PAIR case=4 batch=19 pair=21 record_us=15.800,13.200 submit_us=29.600,30.100 fence_us=133.100,123.500 tail_us=162.700,153.600 gpu_us=93.700,92.700
DR34_CBV_PAIR case=4 batch=19 pair=22 record_us=13.300,13.400 submit_us=30.100,29.200 fence_us=125.000,129.800 tail_us=155.100,159.000 gpu_us=88.100,86.900
DR34_CBV_PAIR case=4 batch=19 pair=23 record_us=13.400,13.600 submit_us=29.400,30.200 fence_us=129.600,125.100 tail_us=159.100,155.500 gpu_us=89.400,93.600
DR34_CBV_PAIR case=4 batch=19 pair=24 record_us=13.300,13.000 submit_us=30.900,29.900 fence_us=131.400,124.000 tail_us=162.500,154.000 gpu_us=88.400,91.900
DR34_CBV_PAIR case=4 batch=19 pair=25 record_us=13.300,14.400 submit_us=30.400,30.800 fence_us=135.400,97.500 tail_us=165.800,128.400 gpu_us=111.400,73.300
DR34_CBV_PAIR case=4 batch=19 pair=26 record_us=13.400,21.200 submit_us=30.200,93.200 fence_us=123.600,78.800 tail_us=154.000,172.100 gpu_us=85.000,35.100
DR34_CBV_PAIR case=4 batch=19 pair=27 record_us=16.600,18.500 submit_us=39.600,48.800 fence_us=118.500,110.200 tail_us=158.200,159.100 gpu_us=91.200,92.300
DR34_CBV_PAIR case=4 batch=19 pair=28 record_us=15.400,13.500 submit_us=32.400,30.800 fence_us=124.900,131.400 tail_us=157.300,162.300 gpu_us=85.900,100.600
DR34_CBV_PAIR case=4 batch=19 pair=29 record_us=14.000,13.800 submit_us=31.200,30.900 fence_us=123.200,129.300 tail_us=154.500,160.300 gpu_us=94.800,90.100
DR34_CBV_PAIR case=4 batch=19 pair=30 record_us=14.400,14.000 submit_us=32.100,30.100 fence_us=129.300,124.900 tail_us=161.500,155.000 gpu_us=94.300,88.200
DR34_CBV_PAIR case=4 batch=19 pair=31 record_us=18.400,13.500 submit_us=32.400,30.900 fence_us=129.500,113.200 tail_us=162.100,144.200 gpu_us=92.100,87.700
DR34_CBV_TAIL case=4 batch=19 phase=0 aa=false median_pct=-1.413428 p95_pct=-16.371681 max_pct=-39.772727
DR34_CBV_TAIL case=4 batch=19 phase=1 aa=false median_pct=-0.967742 p95_pct=34.595960 max_pct=134.170854
DR34_CBV_TAIL case=4 batch=19 phase=2 aa=false median_pct=-3.189420 p95_pct=-13.312102 max_pct=-10.272670
DR34_CBV_TAIL case=4 batch=19 phase=3 aa=false median_pct=-2.027449 p95_pct=-9.848088 max_pct=-12.016293
DR34_CBV_TAIL case=4 batch=19 phase=4 aa=false median_pct=-0.553097 p95_pct=-9.425494 max_pct=-13.640239
DR34_CBV_PAIR case=4 batch=128 pair=0 record_us=92.400,108.800 submit_us=60.200,61.900 fence_us=648.100,638.400 tail_us=708.400,700.300 gpu_us=616.600,592.700
DR34_CBV_PAIR case=4 batch=128 pair=1 record_us=95.500,84.300 submit_us=61.700,62.000 fence_us=645.700,677.200 tail_us=707.400,739.300 gpu_us=623.200,645.000
DR34_CBV_PAIR case=4 batch=128 pair=2 record_us=148.500,90.200 submit_us=60.400,61.800 fence_us=594.300,680.500 tail_us=654.800,742.400 gpu_us=568.700,648.700
DR34_CBV_PAIR case=4 batch=128 pair=3 record_us=84.400,87.600 submit_us=56.600,58.900 fence_us=615.700,670.300 tail_us=672.600,729.300 gpu_us=594.900,641.800
DR34_CBV_PAIR case=4 batch=128 pair=4 record_us=84.500,90.100 submit_us=61.100,60.900 fence_us=634.800,605.200 tail_us=696.000,666.200 gpu_us=597.400,580.800
DR34_CBV_PAIR case=4 batch=128 pair=5 record_us=89.400,92.100 submit_us=61.700,66.600 fence_us=621.300,609.500 tail_us=683.100,676.200 gpu_us=586.900,580.300
DR34_CBV_PAIR case=4 batch=128 pair=6 record_us=90.100,87.400 submit_us=62.500,60.300 fence_us=636.900,585.900 tail_us=699.400,646.300 gpu_us=595.900,546.100
DR34_CBV_PAIR case=4 batch=128 pair=7 record_us=91.100,86.100 submit_us=60.000,61.100 fence_us=633.400,581.800 tail_us=693.500,642.900 gpu_us=586.900,550.800
DR34_CBV_PAIR case=4 batch=128 pair=8 record_us=90.000,85.800 submit_us=61.400,60.000 fence_us=628.500,529.500 tail_us=690.000,589.500 gpu_us=596.500,496.300
DR34_CBV_PAIR case=4 batch=128 pair=9 record_us=84.800,88.600 submit_us=61.300,61.100 fence_us=608.300,563.300 tail_us=669.600,624.400 gpu_us=574.900,532.100
DR34_CBV_PAIR case=4 batch=128 pair=10 record_us=85.100,87.200 submit_us=64.000,60.000 fence_us=619.800,554.900 tail_us=684.000,615.000 gpu_us=579.100,523.900
DR34_CBV_PAIR case=4 batch=128 pair=11 record_us=85.700,88.200 submit_us=60.500,60.700 fence_us=552.000,529.000 tail_us=612.600,589.800 gpu_us=514.000,489.500
DR34_CBV_PAIR case=4 batch=128 pair=12 record_us=89.400,87.200 submit_us=62.000,60.800 fence_us=614.400,604.800 tail_us=676.400,665.700 gpu_us=579.300,568.700
DR34_CBV_PAIR case=4 batch=128 pair=13 record_us=88.800,84.400 submit_us=60.200,73.500 fence_us=615.000,558.900 tail_us=675.200,632.400 gpu_us=580.000,521.600
DR34_CBV_PAIR case=4 batch=128 pair=14 record_us=87.100,100.600 submit_us=61.400,60.700 fence_us=627.200,578.000 tail_us=688.800,638.700 gpu_us=595.000,541.900
DR34_CBV_PAIR case=4 batch=128 pair=15 record_us=85.800,85.300 submit_us=61.100,61.000 fence_us=651.800,507.800 tail_us=713.000,568.800 gpu_us=634.500,474.700
DR34_CBV_PAIR case=4 batch=128 pair=16 record_us=85.300,86.400 submit_us=57.900,60.300 fence_us=603.000,589.100 tail_us=661.000,649.500 gpu_us=569.900,567.400
DR34_CBV_PAIR case=4 batch=128 pair=17 record_us=86.200,86.900 submit_us=59.600,58.100 fence_us=556.100,518.100 tail_us=615.800,576.300 gpu_us=510.700,475.100
DR34_CBV_PAIR case=4 batch=128 pair=18 record_us=89.000,86.900 submit_us=64.200,60.900 fence_us=607.100,548.000 tail_us=671.400,609.000 gpu_us=577.100,518.100
DR34_CBV_PAIR case=4 batch=128 pair=19 record_us=87.200,85.900 submit_us=61.000,61.000 fence_us=656.900,514.100 tail_us=718.000,575.200 gpu_us=623.400,483.500
DR34_CBV_PAIR case=4 batch=128 pair=20 record_us=90.400,85.900 submit_us=59.100,61.500 fence_us=630.200,552.800 tail_us=689.300,614.400 gpu_us=599.600,514.600
DR34_CBV_PAIR case=4 batch=128 pair=21 record_us=85.800,86.500 submit_us=61.000,61.900 fence_us=635.800,545.500 tail_us=696.900,607.400 gpu_us=597.200,503.900
DR34_CBV_PAIR case=4 batch=128 pair=22 record_us=102.900,87.900 submit_us=62.100,62.300 fence_us=618.600,521.400 tail_us=680.700,583.900 gpu_us=591.000,486.700
DR34_CBV_PAIR case=4 batch=128 pair=23 record_us=94.800,90.700 submit_us=64.000,63.000 fence_us=636.300,529.700 tail_us=700.500,592.800 gpu_us=595.000,499.800
DR34_CBV_PAIR case=4 batch=128 pair=24 record_us=112.200,100.200 submit_us=62.700,64.300 fence_us=621.800,599.700 tail_us=684.600,664.200 gpu_us=586.000,569.300
DR34_CBV_PAIR case=4 batch=128 pair=25 record_us=102.100,108.200 submit_us=71.500,62.800 fence_us=639.100,596.700 tail_us=710.700,659.600 gpu_us=616.100,559.600
DR34_CBV_PAIR case=4 batch=128 pair=26 record_us=114.600,114.300 submit_us=64.500,63.500 fence_us=663.600,576.100 tail_us=728.200,639.700 gpu_us=627.600,543.400
DR34_CBV_PAIR case=4 batch=128 pair=27 record_us=130.500,132.200 submit_us=61.200,63.100 fence_us=653.900,603.000 tail_us=715.100,666.300 gpu_us=609.100,567.200
DR34_CBV_PAIR case=4 batch=128 pair=28 record_us=130.900,135.300 submit_us=64.900,63.200 fence_us=617.200,579.500 tail_us=682.100,642.700 gpu_us=570.800,547.400
DR34_CBV_PAIR case=4 batch=128 pair=29 record_us=135.000,163.800 submit_us=73.100,94.300 fence_us=678.400,556.400 tail_us=751.700,651.200 gpu_us=643.700,535.900
DR34_CBV_PAIR case=4 batch=128 pair=30 record_us=190.200,113.700 submit_us=62.700,63.700 fence_us=706.100,572.400 tail_us=768.900,636.200 gpu_us=658.800,534.500
DR34_CBV_PAIR case=4 batch=128 pair=31 record_us=91.300,120.700 submit_us=63.700,63.800 fence_us=609.800,607.400 tail_us=673.600,671.200 gpu_us=587.000,571.000
DR34_CBV_TAIL case=4 batch=128 phase=0 aa=false median_pct=-2.220988 p95_pct=-8.888889 max_pct=-13.880126
DR34_CBV_TAIL case=4 batch=128 phase=1 aa=false median_pct=0.407166 p95_pct=2.797203 max_pct=29.001368
DR34_CBV_TAIL case=4 batch=128 phase=2 aa=false median_pct=-8.091105 p95_pct=-0.176887 max_pct=-3.625549
DR34_CBV_TAIL case=4 batch=128 phase=3 aa=false median_pct=-6.944344 p95_pct=-1.649594 max_pct=-3.446482
DR34_CBV_TAIL case=4 batch=128 phase=4 aa=false median_pct=-8.790655 p95_pct=0.201957 max_pct=-1.533090
DR34_CBV_PAIR case=5 batch=19 pair=0 record_us=28.900,14.400 submit_us=41.700,31.100 fence_us=89.800,94.200 tail_us=131.600,125.400 gpu_us=58.600,59.100
DR34_CBV_PAIR case=5 batch=19 pair=1 record_us=13.900,14.000 submit_us=30.800,30.900 fence_us=83.800,83.300 tail_us=114.700,114.300 gpu_us=48.600,48.600
DR34_CBV_PAIR case=5 batch=19 pair=2 record_us=14.800,13.900 submit_us=33.100,30.700 fence_us=84.800,72.500 tail_us=118.000,103.200 gpu_us=44.700,38.600
DR34_CBV_PAIR case=5 batch=19 pair=3 record_us=14.000,19.900 submit_us=31.200,32.800 fence_us=77.000,72.600 tail_us=108.200,105.500 gpu_us=43.900,41.500
DR34_CBV_PAIR case=5 batch=19 pair=4 record_us=16.000,15.100 submit_us=37.300,31.400 fence_us=86.600,116.600 tail_us=124.100,148.000 gpu_us=46.600,77.900
DR34_CBV_PAIR case=5 batch=19 pair=5 record_us=13.900,14.300 submit_us=32.700,32.500 fence_us=72.500,82.200 tail_us=105.400,114.800 gpu_us=53.200,46.100
DR34_CBV_PAIR case=5 batch=19 pair=6 record_us=14.000,14.300 submit_us=32.200,49.200 fence_us=76.100,40.500 tail_us=108.400,89.900 gpu_us=46.400,30.300
DR34_CBV_PAIR case=5 batch=19 pair=7 record_us=13.200,14.000 submit_us=29.700,31.700 fence_us=80.400,92.100 tail_us=110.100,123.900 gpu_us=47.400,53.500
DR34_CBV_PAIR case=5 batch=19 pair=8 record_us=13.700,13.800 submit_us=31.600,30.200 fence_us=87.900,82.200 tail_us=119.500,112.600 gpu_us=61.300,55.200
DR34_CBV_PAIR case=5 batch=19 pair=9 record_us=14.800,14.000 submit_us=29.100,30.400 fence_us=82.500,90.500 tail_us=111.800,121.000 gpu_us=55.400,56.600
DR34_CBV_PAIR case=5 batch=19 pair=10 record_us=14.100,13.900 submit_us=30.000,30.100 fence_us=77.500,88.600 tail_us=107.600,118.800 gpu_us=58.100,55.300
DR34_CBV_PAIR case=5 batch=19 pair=11 record_us=13.700,13.600 submit_us=31.100,31.300 fence_us=78.500,71.000 tail_us=109.600,102.300 gpu_us=46.400,43.700
DR34_CBV_PAIR case=5 batch=19 pair=12 record_us=14.800,13.300 submit_us=32.300,33.500 fence_us=84.400,76.300 tail_us=116.700,109.800 gpu_us=45.000,56.600
DR34_CBV_PAIR case=5 batch=19 pair=13 record_us=13.200,13.800 submit_us=29.100,31.700 fence_us=109.100,89.900 tail_us=138.200,121.700 gpu_us=54.500,62.600
DR34_CBV_PAIR case=5 batch=19 pair=14 record_us=18.900,14.400 submit_us=39.500,31.300 fence_us=96.300,75.900 tail_us=135.900,107.400 gpu_us=62.500,45.400
DR34_CBV_PAIR case=5 batch=19 pair=15 record_us=16.700,14.200 submit_us=28.300,31.300 fence_us=83.600,74.300 tail_us=112.000,105.700 gpu_us=45.200,43.200
DR34_CBV_PAIR case=5 batch=19 pair=16 record_us=14.600,14.600 submit_us=31.900,29.600 fence_us=71.600,84.500 tail_us=103.500,114.100 gpu_us=39.000,53.600
DR34_CBV_PAIR case=5 batch=19 pair=17 record_us=13.800,14.000 submit_us=29.900,30.700 fence_us=90.100,62.100 tail_us=120.200,92.800 gpu_us=33.800,29.200
DR34_CBV_PAIR case=5 batch=19 pair=18 record_us=14.500,13.200 submit_us=31.100,30.100 fence_us=79.700,65.400 tail_us=110.900,95.700 gpu_us=45.300,38.100
DR34_CBV_PAIR case=5 batch=19 pair=19 record_us=14.300,13.400 submit_us=35.300,29.500 fence_us=74.600,69.500 tail_us=109.900,99.000 gpu_us=39.500,37.800
DR34_CBV_PAIR case=5 batch=19 pair=20 record_us=14.600,13.800 submit_us=30.100,29.800 fence_us=72.600,83.300 tail_us=102.800,113.200 gpu_us=42.200,42.500
DR34_CBV_PAIR case=5 batch=19 pair=21 record_us=13.800,14.100 submit_us=29.800,31.700 fence_us=77.800,60.200 tail_us=107.600,91.900 gpu_us=44.500,42.800
DR34_CBV_PAIR case=5 batch=19 pair=22 record_us=14.300,14.200 submit_us=31.100,28.300 fence_us=89.000,97.000 tail_us=120.100,125.300 gpu_us=59.500,60.600
DR34_CBV_PAIR case=5 batch=19 pair=23 record_us=17.200,13.900 submit_us=37.400,31.000 fence_us=94.100,88.000 tail_us=131.500,119.000 gpu_us=53.500,58.400
DR34_CBV_PAIR case=5 batch=19 pair=24 record_us=15.200,14.300 submit_us=33.000,31.600 fence_us=77.900,80.100 tail_us=111.100,111.900 gpu_us=45.500,39.900
DR34_CBV_PAIR case=5 batch=19 pair=25 record_us=13.700,15.200 submit_us=29.300,30.200 fence_us=75.200,83.000 tail_us=104.500,113.200 gpu_us=43.500,60.100
DR34_CBV_PAIR case=5 batch=19 pair=26 record_us=14.100,13.700 submit_us=30.900,28.700 fence_us=87.500,88.600 tail_us=118.600,117.400 gpu_us=59.400,64.000
DR34_CBV_PAIR case=5 batch=19 pair=27 record_us=13.300,14.300 submit_us=29.500,30.900 fence_us=81.500,72.300 tail_us=111.100,103.400 gpu_us=56.200,52.000
DR34_CBV_PAIR case=5 batch=19 pair=28 record_us=14.000,17.500 submit_us=28.800,42.900 fence_us=87.100,72.900 tail_us=116.000,115.800 gpu_us=44.200,47.400
DR34_CBV_PAIR case=5 batch=19 pair=29 record_us=13.900,15.000 submit_us=31.000,31.700 fence_us=76.500,84.900 tail_us=107.500,116.700 gpu_us=49.800,47.700
DR34_CBV_PAIR case=5 batch=19 pair=30 record_us=14.600,22.100 submit_us=32.500,42.800 fence_us=83.900,69.700 tail_us=116.500,112.800 gpu_us=45.600,40.800
DR34_CBV_PAIR case=5 batch=19 pair=31 record_us=13.800,15.700 submit_us=29.700,35.000 fence_us=92.800,77.000 tail_us=122.600,112.100 gpu_us=62.400,44.500
DR34_CBV_TAIL case=5 batch=19 phase=0 aa=true median_pct=0.354610 p95_pct=5.291005 max_pct=-23.529412
DR34_CBV_TAIL case=5 batch=19 phase=1 aa=true median_pct=0.321543 p95_pct=8.607595 max_pct=17.985612
DR34_CBV_TAIL case=5 batch=19 phase=2 aa=true median_pct=-2.287778 p95_pct=0.726895 max_pct=6.874427
DR34_CBV_TAIL case=5 batch=19 phase=3 aa=true median_pct=0.983021 p95_pct=-7.726269 max_pct=7.091172
DR34_CBV_TAIL case=5 batch=19 phase=4 aa=true median_pct=2.258065 p95_pct=2.564103 max_pct=24.640000
DR34_CBV_PAIR case=5 batch=128 pair=0 record_us=90.300,90.000 submit_us=56.100,56.700 fence_us=331.800,255.400 tail_us=387.900,312.200 gpu_us=300.900,225.500
DR34_CBV_PAIR case=5 batch=128 pair=1 record_us=86.300,83.900 submit_us=59.900,60.900 fence_us=278.500,304.300 tail_us=338.500,365.200 gpu_us=250.700,265.100
DR34_CBV_PAIR case=5 batch=128 pair=2 record_us=86.500,132.600 submit_us=60.100,136.800 fence_us=349.100,284.100 tail_us=409.200,421.000 gpu_us=329.700,246.300
DR34_CBV_PAIR case=5 batch=128 pair=3 record_us=85.300,91.300 submit_us=63.700,65.500 fence_us=327.700,362.600 tail_us=391.500,428.200 gpu_us=296.800,318.100
DR34_CBV_PAIR case=5 batch=128 pair=4 record_us=87.200,87.200 submit_us=61.900,61.800 fence_us=300.400,387.300 tail_us=362.400,449.200 gpu_us=274.400,355.400
DR34_CBV_PAIR case=5 batch=128 pair=5 record_us=87.200,86.400 submit_us=57.000,59.000 fence_us=300.300,354.600 tail_us=357.300,413.700 gpu_us=267.400,329.100
DR34_CBV_PAIR case=5 batch=128 pair=6 record_us=94.900,83.300 submit_us=62.100,61.000 fence_us=312.800,319.500 tail_us=375.000,380.500 gpu_us=273.700,300.700
DR34_CBV_PAIR case=5 batch=128 pair=7 record_us=84.400,95.400 submit_us=58.400,62.200 fence_us=311.400,358.800 tail_us=369.800,421.100 gpu_us=286.400,323.700
DR34_CBV_PAIR case=5 batch=128 pair=8 record_us=98.600,87.900 submit_us=65.400,62.800 fence_us=292.600,301.800 tail_us=358.000,364.600 gpu_us=257.900,258.000
DR34_CBV_PAIR case=5 batch=128 pair=9 record_us=88.100,88.900 submit_us=62.200,63.100 fence_us=297.900,305.100 tail_us=360.100,368.300 gpu_us=267.100,276.300
DR34_CBV_PAIR case=5 batch=128 pair=10 record_us=92.200,90.300 submit_us=63.200,58.100 fence_us=401.800,309.900 tail_us=465.100,368.100 gpu_us=359.300,267.100
DR34_CBV_PAIR case=5 batch=128 pair=11 record_us=85.000,88.200 submit_us=61.100,67.200 fence_us=303.500,307.000 tail_us=364.600,374.200 gpu_us=278.000,269.900
DR34_CBV_PAIR case=5 batch=128 pair=12 record_us=128.700,89.900 submit_us=61.100,68.000 fence_us=290.400,311.800 tail_us=351.600,379.800 gpu_us=265.300,291.500
DR34_CBV_PAIR case=5 batch=128 pair=13 record_us=87.200,89.900 submit_us=62.100,69.600 fence_us=298.000,327.800 tail_us=360.200,397.500 gpu_us=266.200,301.700
DR34_CBV_PAIR case=5 batch=128 pair=14 record_us=86.300,87.300 submit_us=62.100,58.900 fence_us=388.100,278.600 tail_us=450.300,337.600 gpu_us=354.100,253.600
DR34_CBV_PAIR case=5 batch=128 pair=15 record_us=88.600,87.600 submit_us=59.700,60.700 fence_us=293.200,297.700 tail_us=352.900,358.400 gpu_us=256.800,264.900
DR34_CBV_PAIR case=5 batch=128 pair=16 record_us=86.400,86.900 submit_us=60.700,57.700 fence_us=381.200,337.800 tail_us=442.100,395.600 gpu_us=361.800,317.100
DR34_CBV_PAIR case=5 batch=128 pair=17 record_us=85.800,163.800 submit_us=59.400,72.800 fence_us=308.400,176.800 tail_us=367.800,249.800 gpu_us=270.300,144.600
DR34_CBV_PAIR case=5 batch=128 pair=18 record_us=86.900,84.300 submit_us=63.600,61.100 fence_us=314.100,315.100 tail_us=377.800,376.200 gpu_us=283.100,295.800
DR34_CBV_PAIR case=5 batch=128 pair=19 record_us=85.500,87.200 submit_us=60.500,62.800 fence_us=281.500,297.300 tail_us=342.000,360.100 gpu_us=260.100,260.100
DR34_CBV_PAIR case=5 batch=128 pair=20 record_us=85.100,84.200 submit_us=63.200,58.200 fence_us=391.000,298.000 tail_us=454.200,356.300 gpu_us=360.700,266.300
DR34_CBV_PAIR case=5 batch=128 pair=21 record_us=85.800,87.100 submit_us=60.400,61.700 fence_us=301.000,310.400 tail_us=361.600,372.100 gpu_us=270.500,276.900
DR34_CBV_PAIR case=5 batch=128 pair=22 record_us=84.900,86.400 submit_us=61.200,59.700 fence_us=289.800,337.500 tail_us=351.000,397.400 gpu_us=258.000,303.700
DR34_CBV_PAIR case=5 batch=128 pair=23 record_us=98.200,89.000 submit_us=62.600,66.000 fence_us=301.000,299.600 tail_us=363.600,365.600 gpu_us=277.500,255.700
DR34_CBV_PAIR case=5 batch=128 pair=24 record_us=87.700,164.200 submit_us=61.800,63.700 fence_us=300.200,316.000 tail_us=362.000,379.800 gpu_us=268.000,257.200
DR34_CBV_PAIR case=5 batch=128 pair=25 record_us=90.800,88.700 submit_us=60.100,62.800 fence_us=311.800,368.800 tail_us=372.000,431.700 gpu_us=275.800,338.500
DR34_CBV_PAIR case=5 batch=128 pair=26 record_us=85.800,83.700 submit_us=62.300,61.100 fence_us=298.600,301.300 tail_us=361.000,362.400 gpu_us=253.700,271.200
DR34_CBV_PAIR case=5 batch=128 pair=27 record_us=84.100,85.900 submit_us=60.000,60.600 fence_us=306.400,367.900 tail_us=366.500,428.600 gpu_us=278.600,346.200
DR34_CBV_PAIR case=5 batch=128 pair=28 record_us=85.200,85.500 submit_us=60.100,61.700 fence_us=330.900,298.100 tail_us=391.000,359.900 gpu_us=296.100,257.900
DR34_CBV_PAIR case=5 batch=128 pair=29 record_us=84.500,82.900 submit_us=60.000,61.600 fence_us=291.700,302.300 tail_us=351.800,363.900 gpu_us=258.600,255.700
DR34_CBV_PAIR case=5 batch=128 pair=30 record_us=85.400,85.800 submit_us=61.100,57.100 fence_us=384.000,279.700 tail_us=445.200,336.800 gpu_us=358.000,256.900
DR34_CBV_PAIR case=5 batch=128 pair=31 record_us=84.500,82.500 submit_us=59.600,61.100 fence_us=340.200,326.200 tail_us=400.000,387.300 gpu_us=316.200,297.600
DR34_CBV_TAIL case=5 batch=128 phase=0 aa=true median_pct=1.042270 p95_pct=66.125761 max_pct=27.583528
DR34_CBV_TAIL case=5 batch=128 phase=1 aa=true median_pct=0.900164 p95_pct=14.285714 max_pct=109.174312
DR34_CBV_TAIL case=5 batch=128 phase=2 aa=true median_pct=1.147729 p95_pct=-5.677749 max_pct=-3.608761
DR34_CBV_TAIL case=5 batch=128 phase=3 aa=true median_pct=2.079059 p95_pct=-4.953765 max_pct=-3.418620
DR34_CBV_TAIL case=5 batch=128 phase=4 aa=true median_pct=-1.653944 p95_pct=-4.019961 max_pct=-1.768933
DR34_CBV_PAIR case=6 batch=19 pair=0 record_us=13.600,13.400 submit_us=30.500,30.100 fence_us=82.800,78.600 tail_us=113.300,108.700 gpu_us=40.200,56.300
DR34_CBV_PAIR case=6 batch=19 pair=1 record_us=14.600,13.800 submit_us=30.300,30.500 fence_us=73.600,73.900 tail_us=104.000,104.600 gpu_us=44.300,40.700
DR34_CBV_PAIR case=6 batch=19 pair=2 record_us=14.000,16.400 submit_us=31.000,29.900 fence_us=74.600,85.200 tail_us=105.600,115.100 gpu_us=43.600,40.900
DR34_CBV_PAIR case=6 batch=19 pair=3 record_us=13.200,13.400 submit_us=29.300,31.200 fence_us=73.600,63.600 tail_us=103.000,94.900 gpu_us=38.500,39.600
DR34_CBV_PAIR case=6 batch=19 pair=4 record_us=21.000,19.300 submit_us=30.400,29.500 fence_us=51.600,69.800 tail_us=82.000,99.400 gpu_us=34.000,39.500
DR34_CBV_PAIR case=6 batch=19 pair=5 record_us=19.200,21.000 submit_us=29.300,30.300 fence_us=48.900,77.700 tail_us=78.400,108.100 gpu_us=23.000,41.900
DR34_CBV_PAIR case=6 batch=19 pair=6 record_us=13.800,13.700 submit_us=31.000,29.400 fence_us=74.200,72.000 tail_us=105.200,101.500 gpu_us=40.700,40.700
DR34_CBV_PAIR case=6 batch=19 pair=7 record_us=24.700,16.400 submit_us=39.000,30.600 fence_us=74.600,64.000 tail_us=113.600,94.800 gpu_us=35.300,33.900
DR34_CBV_PAIR case=6 batch=19 pair=8 record_us=19.200,13.800 submit_us=34.000,30.300 fence_us=78.600,76.300 tail_us=112.700,106.700 gpu_us=53.600,39.800
DR34_CBV_PAIR case=6 batch=19 pair=9 record_us=16.900,14.700 submit_us=33.900,84.200 fence_us=92.000,80.100 tail_us=125.900,164.400 gpu_us=49.300,75.500
DR34_CBV_PAIR case=6 batch=19 pair=10 record_us=18.800,17.900 submit_us=32.200,30.300 fence_us=66.300,73.800 tail_us=98.500,104.200 gpu_us=35.600,41.900
DR34_CBV_PAIR case=6 batch=19 pair=11 record_us=20.300,16.000 submit_us=29.400,32.000 fence_us=81.800,74.400 tail_us=111.200,106.500 gpu_us=48.600,52.600
DR34_CBV_PAIR case=6 batch=19 pair=12 record_us=25.200,13.600 submit_us=29.600,28.900 fence_us=83.600,67.200 tail_us=113.200,96.200 gpu_us=55.000,40.400
DR34_CBV_PAIR case=6 batch=19 pair=13 record_us=15.900,13.500 submit_us=31.100,29.700 fence_us=76.000,69.600 tail_us=107.200,99.400 gpu_us=50.500,41.000
DR34_CBV_PAIR case=6 batch=19 pair=14 record_us=16.300,13.300 submit_us=30.200,39.900 fence_us=64.700,68.300 tail_us=95.000,108.300 gpu_us=35.600,43.100
DR34_CBV_PAIR case=6 batch=19 pair=15 record_us=21.300,19.100 submit_us=33.400,36.500 fence_us=75.500,92.300 tail_us=108.900,129.000 gpu_us=46.800,50.900
DR34_CBV_PAIR case=6 batch=19 pair=16 record_us=18.500,13.300 submit_us=29.800,29.100 fence_us=82.200,75.400 tail_us=112.000,104.600 gpu_us=54.900,54.000
DR34_CBV_PAIR case=6 batch=19 pair=17 record_us=13.500,22.800 submit_us=28.000,31.800 fence_us=73.600,88.900 tail_us=101.600,120.900 gpu_us=47.900,54.400
DR34_CBV_PAIR case=6 batch=19 pair=18 record_us=23.400,14.400 submit_us=30.200,32.200 fence_us=73.500,71.400 tail_us=103.700,103.700 gpu_us=35.600,40.700
DR34_CBV_PAIR case=6 batch=19 pair=19 record_us=25.800,13.800 submit_us=29.600,31.200 fence_us=81.000,60.500 tail_us=110.800,91.800 gpu_us=55.400,39.800
DR34_CBV_PAIR case=6 batch=19 pair=20 record_us=17.300,17.500 submit_us=29.000,28.400 fence_us=69.100,81.100 tail_us=98.200,109.600 gpu_us=46.900,46.400
DR34_CBV_PAIR case=6 batch=19 pair=21 record_us=20.800,18.700 submit_us=28.100,30.700 fence_us=66.100,84.000 tail_us=94.400,114.800 gpu_us=43.900,56.400
DR34_CBV_PAIR case=6 batch=19 pair=22 record_us=21.100,20.600 submit_us=28.500,28.400 fence_us=75.000,77.300 tail_us=103.500,105.800 gpu_us=55.200,34.900
DR34_CBV_PAIR case=6 batch=19 pair=23 record_us=17.300,19.600 submit_us=28.900,31.900 fence_us=65.300,77.100 tail_us=94.300,109.100 gpu_us=42.900,50.400
DR34_CBV_PAIR case=6 batch=19 pair=24 record_us=59.200,23.100 submit_us=32.800,43.900 fence_us=61.000,69.700 tail_us=94.000,113.600 gpu_us=28.500,37.500
DR34_CBV_PAIR case=6 batch=19 pair=25 record_us=20.700,25.200 submit_us=33.100,39.000 fence_us=55.600,86.800 tail_us=88.700,125.900 gpu_us=24.600,53.100
DR34_CBV_PAIR case=6 batch=19 pair=26 record_us=22.200,15.900 submit_us=31.300,31.000 fence_us=76.400,87.600 tail_us=107.800,118.700 gpu_us=42.900,54.400
DR34_CBV_PAIR case=6 batch=19 pair=27 record_us=21.800,16.000 submit_us=30.200,28.600 fence_us=66.600,74.000 tail_us=96.900,102.700 gpu_us=35.100,42.200
DR34_CBV_PAIR case=6 batch=19 pair=28 record_us=26.400,23.700 submit_us=31.200,28.300 fence_us=83.500,73.700 tail_us=114.700,102.000 gpu_us=56.400,46.100
DR34_CBV_PAIR case=6 batch=19 pair=29 record_us=14.600,20.300 submit_us=29.600,29.600 fence_us=79.600,79.000 tail_us=109.300,108.600 gpu_us=51.600,51.900
DR34_CBV_PAIR case=6 batch=19 pair=30 record_us=19.200,18.000 submit_us=28.900,28.700 fence_us=68.800,75.100 tail_us=97.700,103.900 gpu_us=31.700,33.500
DR34_CBV_PAIR case=6 batch=19 pair=31 record_us=21.000,29.100 submit_us=31.000,35.500 fence_us=70.900,62.300 tail_us=101.900,97.800 gpu_us=39.100,27.400
DR34_CBV_TAIL case=6 batch=19 phase=0 aa=true median_pct=-14.583333 p95_pct=-4.545455 max_pct=-50.844595
DR34_CBV_TAIL case=6 batch=19 phase=1 aa=true median_pct=0.495868 p95_pct=29.117647 max_pct=115.897436
DR34_CBV_TAIL case=6 batch=19 phase=2 aa=true median_pct=1.150203 p95_pct=6.339713 max_pct=0.326087
DR34_CBV_TAIL case=6 batch=19 phase=3 aa=true median_pct=2.214733 p95_pct=12.467306 max_pct=30.579825
DR34_CBV_TAIL case=6 batch=19 phase=4 aa=true median_pct=-3.121387 p95_pct=1.805054 max_pct=33.865248
DR34_CBV_PAIR case=6 batch=128 pair=0 record_us=103.700,124.400 submit_us=58.900,86.600 fence_us=298.000,306.300 tail_us=357.100,393.000 gpu_us=262.000,277.000
DR34_CBV_PAIR case=6 batch=128 pair=1 record_us=84.300,94.400 submit_us=61.200,62.800 fence_us=274.900,263.000 tail_us=336.200,325.800 gpu_us=243.600,245.600
DR34_CBV_PAIR case=6 batch=128 pair=2 record_us=79.600,82.800 submit_us=60.200,60.700 fence_us=270.600,296.100 tail_us=330.800,356.800 gpu_us=224.000,250.200
DR34_CBV_PAIR case=6 batch=128 pair=3 record_us=80.800,81.400 submit_us=59.200,61.000 fence_us=329.700,287.200 tail_us=389.000,348.200 gpu_us=298.600,251.200
DR34_CBV_PAIR case=6 batch=128 pair=4 record_us=81.300,85.200 submit_us=60.800,60.300 fence_us=291.800,254.700 tail_us=352.700,315.200 gpu_us=248.100,223.000
DR34_CBV_PAIR case=6 batch=128 pair=5 record_us=80.100,82.000 submit_us=60.800,59.500 fence_us=272.400,315.800 tail_us=333.300,375.400 gpu_us=242.200,282.500
DR34_CBV_PAIR case=6 batch=128 pair=6 record_us=84.300,90.900 submit_us=60.400,58.900 fence_us=309.700,281.400 tail_us=370.100,340.400 gpu_us=260.700,253.100
DR34_CBV_PAIR case=6 batch=128 pair=7 record_us=83.600,82.600 submit_us=59.500,60.000 fence_us=378.700,269.800 tail_us=438.200,329.900 gpu_us=345.100,229.800
DR34_CBV_PAIR case=6 batch=128 pair=8 record_us=220.500,82.200 submit_us=77.600,59.600 fence_us=305.600,344.500 tail_us=383.300,404.200 gpu_us=275.100,316.000
DR34_CBV_PAIR case=6 batch=128 pair=9 record_us=112.600,83.400 submit_us=60.400,61.200 fence_us=279.000,275.500 tail_us=339.400,336.900 gpu_us=247.400,232.200
DR34_CBV_PAIR case=6 batch=128 pair=10 record_us=80.800,81.900 submit_us=60.600,59.900 fence_us=286.400,366.100 tail_us=347.200,426.100 gpu_us=256.700,338.400
DR34_CBV_PAIR case=6 batch=128 pair=11 record_us=80.000,80.100 submit_us=59.900,57.300 fence_us=266.600,285.700 tail_us=326.500,343.200 gpu_us=230.200,259.200
DR34_CBV_PAIR case=6 batch=128 pair=12 record_us=82.500,81.100 submit_us=60.200,59.700 fence_us=306.600,279.400 tail_us=367.000,339.200 gpu_us=286.400,249.900
DR34_CBV_PAIR case=6 batch=128 pair=13 record_us=99.700,81.200 submit_us=60.000,60.000 fence_us=257.400,302.600 tail_us=317.400,362.700 gpu_us=219.600,270.000
DR34_CBV_PAIR case=6 batch=128 pair=14 record_us=83.000,92.300 submit_us=61.500,60.300 fence_us=290.500,267.100 tail_us=352.100,327.500 gpu_us=246.700,234.000
DR34_CBV_PAIR case=6 batch=128 pair=15 record_us=81.300,82.400 submit_us=60.000,60.200 fence_us=303.500,299.500 tail_us=363.700,359.900 gpu_us=258.100,268.800
DR34_CBV_PAIR case=6 batch=128 pair=16 record_us=94.900,83.200 submit_us=61.600,62.800 fence_us=302.700,260.500 tail_us=364.500,323.500 gpu_us=254.700,233.000
DR34_CBV_PAIR case=6 batch=128 pair=17 record_us=86.000,93.700 submit_us=59.900,62.400 fence_us=358.800,301.700 tail_us=418.700,364.200 gpu_us=318.400,267.600
DR34_CBV_PAIR case=6 batch=128 pair=18 record_us=81.800,81.100 submit_us=58.100,61.100 fence_us=303.900,299.000 tail_us=362.100,360.300 gpu_us=274.400,256.500
DR34_CBV_PAIR case=6 batch=128 pair=19 record_us=89.000,98.300 submit_us=82.700,63.600 fence_us=280.700,303.600 tail_us=363.500,367.200 gpu_us=246.700,269.400
DR34_CBV_PAIR case=6 batch=128 pair=20 record_us=84.000,105.300 submit_us=61.100,61.100 fence_us=279.700,283.600 tail_us=340.900,344.700 gpu_us=247.900,249.600
DR34_CBV_PAIR case=6 batch=128 pair=21 record_us=82.900,86.700 submit_us=60.500,62.000 fence_us=270.000,302.200 tail_us=330.700,364.200 gpu_us=250.000,277.900
DR34_CBV_PAIR case=6 batch=128 pair=22 record_us=84.200,83.900 submit_us=61.000,61.600 fence_us=338.800,367.400 tail_us=399.800,429.100 gpu_us=306.200,345.000
DR34_CBV_PAIR case=6 batch=128 pair=23 record_us=89.200,83.900 submit_us=65.900,56.900 fence_us=287.000,302.800 tail_us=352.900,359.900 gpu_us=252.600,264.600
DR34_CBV_PAIR case=6 batch=128 pair=24 record_us=104.200,91.600 submit_us=63.700,62.700 fence_us=244.000,286.600 tail_us=307.800,349.500 gpu_us=209.700,257.200
DR34_CBV_PAIR case=6 batch=128 pair=25 record_us=88.600,86.300 submit_us=61.800,66.100 fence_us=302.100,271.700 tail_us=363.900,337.900 gpu_us=261.500,227.200
DR34_CBV_PAIR case=6 batch=128 pair=26 record_us=84.900,84.800 submit_us=62.800,60.400 fence_us=282.200,279.200 tail_us=345.000,339.700 gpu_us=250.800,246.800
DR34_CBV_PAIR case=6 batch=128 pair=27 record_us=83.900,93.900 submit_us=60.500,60.600 fence_us=309.800,283.600 tail_us=370.500,344.200 gpu_us=274.800,250.100
DR34_CBV_PAIR case=6 batch=128 pair=28 record_us=85.300,83.300 submit_us=81.400,61.700 fence_us=303.900,310.200 tail_us=385.300,372.000 gpu_us=285.600,281.900
DR34_CBV_PAIR case=6 batch=128 pair=29 record_us=86.600,103.200 submit_us=59.100,60.900 fence_us=375.300,318.500 tail_us=434.600,379.500 gpu_us=339.500,276.900
DR34_CBV_PAIR case=6 batch=128 pair=30 record_us=83.700,83.700 submit_us=58.500,59.900 fence_us=274.600,308.200 tail_us=333.200,368.100 gpu_us=249.300,284.000
DR34_CBV_PAIR case=6 batch=128 pair=31 record_us=83.800,92.000 submit_us=60.900,61.900 fence_us=280.100,299.700 tail_us=341.000,361.700 gpu_us=250.800,264.100
DR34_CBV_TAIL case=6 batch=128 phase=0 aa=true median_pct=-0.237812 p95_pct=-6.483126 max_pct=-43.582766
DR34_CBV_TAIL case=6 batch=128 phase=1 aa=true median_pct=0.412882 p95_pct=-18.796069 max_pct=4.715840
DR34_CBV_TAIL case=6 batch=128 phase=2 aa=true median_pct=2.198180 p95_pct=-2.451372 max_pct=-2.983892
DR34_CBV_TAIL case=6 batch=128 phase=3 aa=true median_pct=0.943662 p95_pct=-1.955821 max_pct=-2.076677
DR34_CBV_TAIL case=6 batch=128 phase=4 aa=true median_pct=1.793810 p95_pct=-0.324006 max_pct=-0.028977
DR34_CBV_PAIR case=7 batch=19 pair=0 record_us=13.800,13.900 submit_us=30.400,30.800 fence_us=120.100,123.700 tail_us=150.600,154.500 gpu_us=98.100,86.200
DR34_CBV_PAIR case=7 batch=19 pair=1 record_us=14.700,13.500 submit_us=30.800,30.900 fence_us=142.700,108.400 tail_us=173.500,139.300 gpu_us=102.900,78.300
DR34_CBV_PAIR case=7 batch=19 pair=2 record_us=14.500,15.200 submit_us=30.700,29.100 fence_us=134.400,117.000 tail_us=165.200,146.100 gpu_us=106.000,89.800
DR34_CBV_PAIR case=7 batch=19 pair=3 record_us=13.700,14.000 submit_us=28.100,30.500 fence_us=92.600,96.200 tail_us=120.800,126.700 gpu_us=57.200,74.900
DR34_CBV_PAIR case=7 batch=19 pair=4 record_us=14.700,14.200 submit_us=31.000,30.000 fence_us=125.800,143.700 tail_us=156.800,173.800 gpu_us=92.800,105.600
DR34_CBV_PAIR case=7 batch=19 pair=5 record_us=14.000,14.800 submit_us=29.400,30.100 fence_us=119.700,137.900 tail_us=149.300,168.000 gpu_us=86.300,100.600
DR34_CBV_PAIR case=7 batch=19 pair=6 record_us=15.000,15.500 submit_us=30.300,31.700 fence_us=127.400,133.300 tail_us=157.700,165.000 gpu_us=95.600,88.500
DR34_CBV_PAIR case=7 batch=19 pair=7 record_us=13.800,14.200 submit_us=30.300,30.900 fence_us=121.300,109.200 tail_us=151.700,140.200 gpu_us=83.000,86.800
DR34_CBV_PAIR case=7 batch=19 pair=8 record_us=14.000,20.600 submit_us=30.400,38.600 fence_us=125.900,133.500 tail_us=156.400,172.100 gpu_us=92.400,89.900
DR34_CBV_PAIR case=7 batch=19 pair=9 record_us=14.500,15.500 submit_us=31.300,34.700 fence_us=130.200,128.700 tail_us=161.600,163.400 gpu_us=96.800,92.100
DR34_CBV_PAIR case=7 batch=19 pair=10 record_us=13.900,13.400 submit_us=33.200,30.500 fence_us=124.000,120.100 tail_us=157.300,150.700 gpu_us=94.900,89.100
DR34_CBV_PAIR case=7 batch=19 pair=11 record_us=18.000,13.900 submit_us=50.700,33.500 fence_us=82.900,119.200 tail_us=133.700,152.800 gpu_us=53.100,86.700
DR34_CBV_PAIR case=7 batch=19 pair=12 record_us=15.200,14.300 submit_us=30.300,32.000 fence_us=127.900,116.800 tail_us=158.200,149.000 gpu_us=98.200,82.200
DR34_CBV_PAIR case=7 batch=19 pair=13 record_us=15.000,22.300 submit_us=31.600,36.300 fence_us=129.300,102.400 tail_us=160.900,138.700 gpu_us=95.900,80.600
DR34_CBV_PAIR case=7 batch=19 pair=14 record_us=15.100,13.900 submit_us=33.700,30.100 fence_us=119.200,121.300 tail_us=153.300,151.600 gpu_us=94.700,87.800
DR34_CBV_PAIR case=7 batch=19 pair=15 record_us=14.600,13.900 submit_us=29.200,31.500 fence_us=133.800,124.300 tail_us=163.200,155.900 gpu_us=103.300,94.700
DR34_CBV_PAIR case=7 batch=19 pair=16 record_us=13.200,22.200 submit_us=30.100,33.300 fence_us=121.000,114.100 tail_us=151.200,147.600 gpu_us=90.100,86.900
DR34_CBV_PAIR case=7 batch=19 pair=17 record_us=17.200,13.600 submit_us=39.200,31.100 fence_us=126.500,125.600 tail_us=165.800,156.900 gpu_us=89.700,95.300
DR34_CBV_PAIR case=7 batch=19 pair=18 record_us=18.400,16.300 submit_us=35.000,30.500 fence_us=109.600,128.800 tail_us=144.800,159.400 gpu_us=85.000,92.700
DR34_CBV_PAIR case=7 batch=19 pair=19 record_us=14.500,19.600 submit_us=29.700,32.600 fence_us=126.700,128.000 tail_us=156.400,160.600 gpu_us=105.400,99.300
DR34_CBV_PAIR case=7 batch=19 pair=20 record_us=15.400,17.400 submit_us=33.100,31.800 fence_us=117.700,116.200 tail_us=150.800,148.100 gpu_us=94.300,95.000
DR34_CBV_PAIR case=7 batch=19 pair=21 record_us=14.400,16.200 submit_us=29.800,31.500 fence_us=123.400,125.000 tail_us=153.400,156.500 gpu_us=103.500,95.300
DR34_CBV_PAIR case=7 batch=19 pair=22 record_us=13.800,60.300 submit_us=29.700,30.100 fence_us=140.100,116.300 tail_us=169.800,146.600 gpu_us=98.200,83.900
DR34_CBV_PAIR case=7 batch=19 pair=23 record_us=14.600,38.500 submit_us=31.200,32.000 fence_us=115.200,124.000 tail_us=146.500,156.000 gpu_us=91.300,82.400
DR34_CBV_PAIR case=7 batch=19 pair=24 record_us=17.100,21.400 submit_us=32.500,31.300 fence_us=128.300,111.200 tail_us=160.900,142.500 gpu_us=105.200,65.500
DR34_CBV_PAIR case=7 batch=19 pair=25 record_us=14.700,17.800 submit_us=32.800,38.600 fence_us=132.900,120.100 tail_us=165.800,158.700 gpu_us=97.400,91.100
DR34_CBV_PAIR case=7 batch=19 pair=26 record_us=13.900,14.200 submit_us=31.300,31.000 fence_us=132.400,125.200 tail_us=163.900,156.300 gpu_us=89.100,94.000
DR34_CBV_PAIR case=7 batch=19 pair=27 record_us=17.200,14.000 submit_us=31.200,31.300 fence_us=114.700,117.800 tail_us=145.900,149.200 gpu_us=89.900,85.600
DR34_CBV_PAIR case=7 batch=19 pair=28 record_us=14.400,13.800 submit_us=31.700,29.700 fence_us=126.000,111.500 tail_us=157.700,141.300 gpu_us=95.600,80.900
DR34_CBV_PAIR case=7 batch=19 pair=29 record_us=22.100,19.100 submit_us=29.800,31.800 fence_us=128.700,143.900 tail_us=158.700,175.800 gpu_us=98.500,105.900
DR34_CBV_PAIR case=7 batch=19 pair=30 record_us=22.200,18.700 submit_us=30.600,30.100 fence_us=129.100,109.300 tail_us=160.100,139.400 gpu_us=96.600,76.500
DR34_CBV_PAIR case=7 batch=19 pair=31 record_us=14.400,13.400 submit_us=31.800,30.800 fence_us=129.500,123.800 tail_us=161.400,154.600 gpu_us=96.200,88.600
DR34_CBV_TAIL case=7 batch=19 phase=0 aa=false median_pct=2.739726 p95_pct=74.208145 max_pct=171.621622
DR34_CBV_TAIL case=7 batch=19 phase=1 aa=false median_pct=0.970874 p95_pct=-1.530612 max_pct=-23.865878
DR34_CBV_TAIL case=7 batch=19 phase=2 aa=false median_pct=-4.396040 p95_pct=2.569593 max_pct=0.840925
DR34_CBV_TAIL case=7 batch=19 phase=3 aa=false median_pct=-2.444444 p95_pct=2.355713 max_pct=1.325648
DR34_CBV_TAIL case=7 batch=19 phase=4 aa=false median_pct=-7.374477 p95_pct=0.189753 max_pct=-0.094340
DR34_CBV_PAIR case=7 batch=128 pair=0 record_us=132.600,156.100 submit_us=66.300,68.900 fence_us=680.300,645.100 tail_us=746.700,714.100 gpu_us=654.300,592.200
DR34_CBV_PAIR case=7 batch=128 pair=1 record_us=142.400,116.500 submit_us=67.300,64.000 fence_us=718.600,600.300 tail_us=786.000,664.400 gpu_us=675.000,569.200
DR34_CBV_PAIR case=7 batch=128 pair=2 record_us=137.100,127.700 submit_us=66.800,64.600 fence_us=640.100,630.600 tail_us=706.900,695.400 gpu_us=615.300,593.600
DR34_CBV_PAIR case=7 batch=128 pair=3 record_us=128.200,130.000 submit_us=65.500,67.500 fence_us=660.200,650.400 tail_us=725.900,717.900 gpu_us=630.700,615.400
DR34_CBV_PAIR case=7 batch=128 pair=4 record_us=91.900,105.800 submit_us=66.500,68.600 fence_us=674.700,497.200 tail_us=741.400,565.900 gpu_us=648.000,458.000
DR34_CBV_PAIR case=7 batch=128 pair=5 record_us=92.400,104.800 submit_us=64.400,68.100 fence_us=633.500,567.400 tail_us=697.900,635.500 gpu_us=595.100,529.300
DR34_CBV_PAIR case=7 batch=128 pair=6 record_us=91.300,89.700 submit_us=64.600,63.900 fence_us=639.200,584.500 tail_us=703.800,648.500 gpu_us=607.700,559.800
DR34_CBV_PAIR case=7 batch=128 pair=7 record_us=88.500,87.900 submit_us=62.300,64.300 fence_us=668.100,608.700 tail_us=730.500,673.100 gpu_us=646.400,548.600
DR34_CBV_PAIR case=7 batch=128 pair=8 record_us=89.600,89.400 submit_us=65.000,67.000 fence_us=652.900,633.200 tail_us=717.900,700.200 gpu_us=631.600,592.600
DR34_CBV_PAIR case=7 batch=128 pair=9 record_us=105.900,93.200 submit_us=80.200,80.000 fence_us=618.800,501.000 tail_us=699.000,581.200 gpu_us=591.600,496.400
DR34_CBV_PAIR case=7 batch=128 pair=10 record_us=93.200,118.200 submit_us=87.500,75.500 fence_us=598.600,467.000 tail_us=686.200,542.500 gpu_us=566.900,435.600
DR34_CBV_PAIR case=7 batch=128 pair=11 record_us=92.100,104.900 submit_us=93.600,92.000 fence_us=626.200,551.200 tail_us=719.900,643.300 gpu_us=614.300,538.700
DR34_CBV_PAIR case=7 batch=128 pair=12 record_us=96.000,90.800 submit_us=83.500,81.200 fence_us=655.300,552.100 tail_us=738.900,633.400 gpu_us=636.400,535.100
DR34_CBV_PAIR case=7 batch=128 pair=13 record_us=90.800,148.900 submit_us=83.800,86.600 fence_us=599.000,543.500 tail_us=682.800,630.200 gpu_us=585.100,532.300
DR34_CBV_PAIR case=7 batch=128 pair=14 record_us=93.300,95.500 submit_us=84.900,80.900 fence_us=610.600,600.400 tail_us=695.500,681.300 gpu_us=578.000,573.000
DR34_CBV_PAIR case=7 batch=128 pair=15 record_us=91.700,107.600 submit_us=158.000,82.400 fence_us=382.000,557.300 tail_us=540.200,639.800 gpu_us=352.400,539.600
DR34_CBV_PAIR case=7 batch=128 pair=16 record_us=93.500,92.200 submit_us=83.000,76.000 fence_us=591.700,536.600 tail_us=674.800,612.600 gpu_us=573.300,530.500
DR34_CBV_PAIR case=7 batch=128 pair=17 record_us=89.000,119.000 submit_us=85.600,71.600 fence_us=563.400,559.400 tail_us=649.200,631.000 gpu_us=548.700,526.500
DR34_CBV_PAIR case=7 batch=128 pair=18 record_us=90.500,102.900 submit_us=81.100,70.000 fence_us=617.000,607.400 tail_us=698.100,677.400 gpu_us=601.400,568.900
DR34_CBV_PAIR case=7 batch=128 pair=19 record_us=91.100,89.400 submit_us=65.900,64.400 fence_us=614.100,584.800 tail_us=680.000,649.200 gpu_us=580.200,550.700
DR34_CBV_PAIR case=7 batch=128 pair=20 record_us=94.400,88.600 submit_us=64.100,63.200 fence_us=645.300,610.100 tail_us=709.400,673.300 gpu_us=610.900,567.600
DR34_CBV_PAIR case=7 batch=128 pair=21 record_us=151.000,92.000 submit_us=63.600,69.000 fence_us=651.000,562.000 tail_us=714.600,631.100 gpu_us=607.500,523.500
DR34_CBV_PAIR case=7 batch=128 pair=22 record_us=88.400,89.200 submit_us=65.400,66.500 fence_us=643.600,575.200 tail_us=709.100,641.800 gpu_us=612.900,549.600
DR34_CBV_PAIR case=7 batch=128 pair=23 record_us=105.200,88.300 submit_us=58.700,63.700 fence_us=639.600,538.300 tail_us=698.300,602.000 gpu_us=602.600,518.200
DR34_CBV_PAIR case=7 batch=128 pair=24 record_us=96.700,88.600 submit_us=64.700,64.500 fence_us=659.700,566.500 tail_us=724.500,631.100 gpu_us=616.800,543.400
DR34_CBV_PAIR case=7 batch=128 pair=25 record_us=120.500,87.700 submit_us=62.200,62.800 fence_us=658.900,606.300 tail_us=721.200,669.200 gpu_us=614.400,580.800
DR34_CBV_PAIR case=7 batch=128 pair=26 record_us=90.700,85.800 submit_us=66.200,63.900 fence_us=657.800,532.700 tail_us=724.100,596.700 gpu_us=625.500,513.000
DR34_CBV_PAIR case=7 batch=128 pair=27 record_us=92.000,119.500 submit_us=66.200,76.400 fence_us=680.000,601.200 tail_us=746.200,677.700 gpu_us=654.200,553.400
DR34_CBV_PAIR case=7 batch=128 pair=28 record_us=89.400,90.200 submit_us=61.900,63.300 fence_us=617.300,580.600 tail_us=679.200,644.000 gpu_us=580.400,548.700
DR34_CBV_PAIR case=7 batch=128 pair=29 record_us=87.600,89.100 submit_us=63.300,80.900 fence_us=676.600,598.900 tail_us=739.900,679.800 gpu_us=621.600,575.100
DR34_CBV_PAIR case=7 batch=128 pair=30 record_us=89.400,106.300 submit_us=62.600,63.900 fence_us=637.700,575.400 tail_us=700.400,639.300 gpu_us=617.700,544.000
DR34_CBV_PAIR case=7 batch=128 pair=31 record_us=87.800,119.500 submit_us=61.700,63.900 fence_us=644.000,534.100 tail_us=706.000,598.000 gpu_us=613.200,499.600
DR34_CBV_TAIL case=7 batch=128 phase=0 aa=false median_pct=2.498642 p95_pct=4.564607 max_pct=3.377483
DR34_CBV_TAIL case=7 batch=128 phase=1 aa=false median_pct=2.649508 p95_pct=-7.478632 max_pct=-41.772152
DR34_CBV_TAIL case=7 batch=128 phase=2 aa=false median_pct=-10.368466 p95_pct=-5.174188 max_pct=-9.490676
DR34_CBV_TAIL case=7 batch=128 phase=3 aa=false median_pct=-9.244350 p95_pct=-4.365877 max_pct=-8.664122
DR34_CBV_TAIL case=7 batch=128 phase=4 aa=false median_pct=-10.888182 p95_pct=-9.277090 max_pct=-8.829630
DR34_CBV_SUBMIT_EXACT words=5600 cases=8
DR34_CBV_SUBMIT_EXACT words=5600 cases=8
```
