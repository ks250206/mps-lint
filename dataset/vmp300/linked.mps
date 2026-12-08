EC-LAB SETTING FILE

Number of linked techniques : 13

EC-LAB for windows v11.62 (software)
Device : VMP-300
Potential control : Ewe
Ewe ctrl range : min = -5.00 V, max = 5.00 V
Comments : Synthetic MPS parser and import fixture.

Technique : 1
Open Circuit Voltage
tR (h:m:s)          0:05:00.000         
dER/dt (mV/h)       0.000               
record              <Ewe>               
dER (mV)            0.000               
dtR (s)             1.000               
E range min (V)     -5.000              
E range max (V)     5.000               

Technique : 2
Chronoamperometry / Chronocoulometry
Ei (V)              0.025               
vs.                 Eoc                 
ti (h:m:s)          0:00:20.000         
Imax                pass                
unit Imax           mA                  
Imin                pass                
unit Imin           mA                  
dQM                 0.000               
unit dQM            mA.h                
record              I                   
dI                  0.000               
unit dI             mA                  
dQ                  0.000               
unit dQ             mA.h                
dt (s)              1.000               
dta (s)             0.000               
E range min (V)     -5.000              
E range max (V)     5.000               
I Range             Auto                
I Range min         Unset               
I Range max         Unset               
I Range init        Unset               
Bandwidth           5                   
goto Ns'            0                   
nc cycles           0                   

Technique : 3
Chronopotentiometry
Is                  0.050               
unit Is             mA                  
vs.                 <None>              
ts (h:m:s)          0:00:30.000         
EM (V)              3.500               
dQM                 0.000               
unit dQM            mA.h                
record              Ewe                 
dEs (mV)            0.000               
dts (s)             1.000               
E range min (V)     -5.000              
E range max (V)     5.000               
I Range             1 mA                
Bandwidth           5                   
goto Ns'            0                   
nc cycles           0                   

Technique : 4
Cyclic Voltammetry
Ei (V)              0.000               
vs.                 Eoc                 
dE/dt               2.000               
dE/dt unit          mV/s                
E1 (V)              0.050               
vs.                 Eoc                 
Step percent        50                  
N                   10                  
E range min (V)     -5.000              
E range max (V)     5.000               
I Range             Auto                
I Range min         Unset               
I Range max         Unset               
I Range init        Unset               
Bandwidth           5                   
E2 (V)              -0.050              
vs.                 Eoc                 
nc cycles           1                   
Reverse Scan        1                   
Ef (V)              0.000               
vs.                 Eoc                 

Technique : 5
Linear Sweep Voltammetry
tR (h:m:s)          0:00:05.000         
dER/dt (mV/h)       0.000               
dER (mV)            0.000               
dtR (s)             1.000               
dE/dt               2.000               
dE/dt unit          mV/s                
Ei (V)              0.000               
vs.                 Eoc                 
EL (V)              0.080               
vs.                 Eoc                 
record              <I>                 
dI                  0.000               
unit dI             mA                  
tI (s)              0.500               
step percent        50                  
N                   10                  
E range min (V)     -5.000              
E range max (V)     5.000               
I Range             Auto                
I Range min         Unset               
I Range max         Unset               
I Range init        Unset               
Bandwidth           5                   

Technique : 6
Potentio Electrochemical Impedance Spectroscopy
Mode                Single sine         
E (V)               0.000               
vs.                 Eoc                 
tE (h:m:s)          0:00:10.000         
record              1                   
dI                  0.000               
unit dI             mA                  
dt (s)              1.000               
fi                  100.000             
unit fi             kHz                 
ff                  1.000               
unit ff             Hz                  
Nd                  6                   
Points              per decade          
spacing             Logarithmic         
Va (mV)             10.000              
pw                  1.00                
Na                  2                   
corr                0                   
E range min (V)     -5.000              
E range max (V)     5.000               
I Range             Auto                
Bandwidth           5                   
nc cycles           0                   
goto Ns'            0                   
nr cycles           0                   
inc. cycle          0                   

Technique : 7
Galvano Electrochemical Impedance Spectroscopy
Mode                Single sine         
Is                  0.000               
unit Is             mA                  
vs.                 <None>              
tIs (h:m:s)         0:00:05.000         
record              1                   
dE (mV)             0.000               
dt (s)              1.000               
fi                  10.000              
unit fi             kHz                 
ff                  2.000               
unit ff             Hz                  
Nd                  6                   
Points              per decade          
spacing             Logarithmic         
Ia/Va               Ia                  
Ia                  0.010               
unit  Ia            mA                  
va pourcent         0.10                
pw                  1.00                
Na                  2                   
corr                0                   
E range min (V)     -5.000              
E range max (V)     5.000               
I Range             1 mA                
Bandwidth           5                   
nc cycles           0                   
goto Ns'            0                   
nr cycles           0                   
inc. cycle          0                   

Technique : 8
Battery Capacity Determination
Set I/C             I                   
Is1                 0.200               
unit Is1            mA                  
N1                  1.00                
I1 sign             > 0                 
t1 (h:m:s)          1:00:00.000         
EM1 (V)             3.600               
EM1 vs.             Ref                 
EM2 (V)             3.000               
EM2 vs.             Ref                 
dE1 (mV)            0.000               
dt1 (s)             1.000               
Hold NONE/EM1/EM2   0                   
tM (h:m:s)          0:00:00.000         
Set I limit         Im                  
Im                  0.020               
unit Im             mA                  
Nl                  1                   
I Range             1 mA                
Bandwidth           5                   
E range min (V)     -5.000              
E range max (V)     5.000               
tR (h:m:s)          0:01:00.000         
dER/dt (mV/h)       0.000               
dER (mV)            0.000               
dtR (s)             1.000               
Charge/Discharge    1                   
Set I/C             I                   
Is2                 -0.200              
unit Is2            mA                  
N2                  1.00                
I2 sign             < 0                 
t2 (h:m:s)          1:00:00.000         
Return Ei           0                   
use C               0                   

Technique : 9
Galvanostatic Cycling with Potential Limitation
Ns                  0                   1                   
Set I/C             I                   I                   
Is                  0.000               0.100               
unit Is             mA                  mA                  
vs.                 <None>              <None>              
N                   1.00                1.00                
I sign              > 0                 > 0                 
t1 (h:m:s)          0:00:00.000         0:10:00.000         
I Range             1 mA                1 mA                
Bandwidth           5                   5                   
dE1 (mV)            0.000               0.000               
dt1 (s)             0.000               1.000               
EM (V)              0.000               3.550               
tM (h:m:s)          0:00:00.000         0:00:00.000         
Im                  0.000               0.000               
unit Im             mA                  mA                  
dI/dt               0.000               0.000               
dunit dI/dt         mA/s                mA/s                
E range min (V)     -5.000              -5.000              
E range max (V)     5.000               5.000               
dq                  0.000               0.000               
unit dq             mA.h                mA.h                
dtq (s)             0.000               1.000               
dQM                 0.000               0.000               
unit dQM            mA.h                mA.h                
dxM                 0.000               0.000               
delta SoC (%)       pass                pass                
tR (h:m:s)          0:01:00.000         0:01:00.000         
dER/dt (mV/h)       0.000               0.000               
dER (mV)            0.000               0.000               
dtR (s)             1.000               1.000               
EL (V)              pass                pass                
goto Ns'            0                   0                   
nc cycles           0                   0                   

Technique : 10
Modular Galvano
Ns                  0                   1                   2                   
Mode                0                   1                   2                   
tR (h:m:s)          0:00:05.000         0:00:05.000         0:00:05.000         
dER/dt (mV/h)       0.000               0.000               0.000               
dER (mV)            0.000               0.000               0.000               
dtR (s)             1.000               1.000               1.000               
Is                  0.050               0.050               0.050               
unit Is             mA                  mA                  mA                  
vs.                 <None>              <None>              <None>              
ts (h:m:s)          0:00:10.000         0:00:10.000         0:00:10.000         
dI/dt               0.010               0.010               0.010               
dunit dI/dt         mA/s                mA/s                mA/s                
Ii                  0.050               0.050               0.050               
unit Ii             mA                  mA                  mA                  
vs.                 <None>              <None>              <None>              
If                  0.100               0.100               0.100               
unit If             mA                  mA                  mA                  
vs.                 <None>              <None>              <None>              
I Range             1 mA                1 mA                1 mA                
Bandwidth           5                   5                   5                   
E range min (V)     -5.000              -5.000              -5.000              
E range max (V)     5.000               5.000               5.000               
dEp (mV)            0.000               0.000               0.000               
dtp (s)             1.000               1.000               1.000               
dqp                 0.000               0.000               0.000               
unit dqp            mA.h                mA.h                mA.h                
EL (V)              3.500               3.500               3.500               
dQM                 0.000               0.000               0.000               
unit dQM            mA.h                mA.h                mA.h                
goto Ns'            0                   0                   0                   
nc cycles           0                   0                   0                   

Technique : 11
Modular Potentio
Ns                  0                   1                   2                   
Mode                0                   1                   2                   
tR (h:m:s)          0:00:05.000         0:00:05.000         0:00:05.000         
dER/dt (mV/h)       0.000               0.000               0.000               
dER (mV)            0.000               0.000               0.000               
dtR (s)             1.000               1.000               1.000               
Es (V)              0.025               0.025               0.025               
vs.                 Eoc                 Eoc                 Eoc                 
ts (h:m:s)          0:00:10.000         0:00:10.000         0:00:10.000         
dE/dt               2.000               2.000               2.000               
dE/dt unit          mV/s                mV/s                mV/s                
Ei (V)              0.000               0.000               0.000               
vs.                 Eoc                 Eoc                 Eoc                 
Ef (V)              0.050               0.050               0.050               
vs.                 Eoc                 Eoc                 Eoc                 
E range min (V)     -5.000              -5.000              -5.000              
E range max (V)     5.000               5.000               5.000               
I Range             Auto                Auto                Auto                
I Range min         Unset               Unset               Unset               
I Range max         Unset               Unset               Unset               
I Range init        Unset               Unset               Unset               
Bandwidth           5                   5                   5                   
record              I                   I                   I                   
dIp                 0.000               0.000               0.000               
unit dIp            mA                  mA                  mA                  
dQp                 0.000               0.000               0.000               
unit dQp            mA.h                mA.h                mA.h                
dtp (s)             1.000               1.000               1.000               
dts (s)             1.000               1.000               1.000               
step percent        50                  50                  50                  
N                   10                  10                  10                  
dQM                 0.000               0.000               0.000               
unit dQM            mA.h                mA.h                mA.h                
Imax                pass                pass                pass                
unit Imax           mA                  mA                  mA                  
Imin                pass                pass                pass                
unit Imin           mA                  mA                  mA                  
goto Ns'            0                   0                   0                   
nc cycles           0                   0                   0                   

Technique : 12
Modulo Bat
Ns                  0                   1                   
ctrl_type           CC-CV               PEIS                
Apply I/C           I                   I                   
current/potential   current             current             
ctrl1_val           0.200               10.000              
ctrl1_val_unit      mA                  mV                  
ctrl1_val_vs                                                
ctrl2_val           3.600               100.000             
ctrl2_val_unit      V                   kHz                 
ctrl2_val_vs                                                
ctrl3_val           0.020               1.000               
ctrl3_val_unit      mA                  Hz                  
ctrl3_val_vs                                                
N                   0.00                0.00                
charge/discharge    Charge              Charge              
charge/discharge_1  Charge              Charge              
Apply I/C_1         I                   I                   
N1                  0.00                0.00                
ctrl4_val           0.000               0.000               
ctrl4_val_unit      mA/s                                    
ctrl5_val           0.000               0.000               
ctrl5_val_unit      mn                                      
ctrl_tM             0                   0                   
ctrl_seq            0                   0                   
ctrl_repeat         0                   0                   
ctrl_trigger        Falling Edge        Falling Edge        
ctrl_TO_t           0.000               0.000               
ctrl_TO_t_unit      s                   s                   
ctrl_Nd             6                   6                   
ctrl_Na             2                   2                   
ctrl_corr           0                   0                   
lim_nb              1                   0                   
lim1_type           Time                Time                
lim1_comp           >                   >                   
lim1_Qprev_pct      100                 100                 
lim1_Q              Q limit             Q limit             
lim1_value          1.000               1.000               
lim1_value_unit     h                   h                   
lim1_action         Next sequence       Next sequence       
lim1_seq            1                   2                   
rec_nb              1                   0                   
rec1_type           Time                Time                
rec1_value          1.000               1.000               
rec1_value_unit     s                   s                   
E range min (V)     -5.000              -5.000              
E range max (V)     5.000               5.000               
I Range             1 mA                1 mA                
I Range min         Unset               Unset               
I Range max         Unset               Unset               
I Range init        Unset               Unset               
auto rest           0                   0                   
Bandwidth           5                   5                   

Technique : 13
Loop
goto Ne             12                  
nt times            1                   
