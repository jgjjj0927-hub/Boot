[Defines]
  PLATFORM_NAME                  = WormBIOS
  PLATFORM_GUID                  = 8f0f1b7a-4c2d-4e9a-9a3b-1a2b3c4d5e6f
  PLATFORM_VERSION               = 1.0
  DSC_SPECIFICATION              = 0x00010005
  SUPPORTED_ARCHITECTURES        = X64
  BUILD_TARGETS                  = RELEASE
  SKUID_IDENTIFIER               = DEFAULT

[Components]
  wormbios/wormbios.inf
